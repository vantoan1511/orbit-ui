pub mod dialog;
pub mod sheet;
pub mod toast;

use std::any::TypeId;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, Context, ElementId, Entity, FocusHandle, Focusable, Global,
    IntoElement, KeyDownEvent, Render, RenderOnce, Subscription, WeakEntity, Window, WindowId,
    actions, deferred, div, prelude::*,
};

use crate::components::overlay::dialog::{
    AlertDialog, Dialog, DialogBuilder, DialogCloseHandler, DialogDecisionHandler,
    render_dialog_layer,
};
use crate::components::overlay::sheet::{Sheet, SheetBuilder, SheetCloseHandler, render_sheet_layer};
use crate::components::overlay::toast::{Toast, ToastRecord, ToastSnapshot, render_toast_stack};
use crate::motion::{MotionClock, MotionPreference, SpringConfig, SpringValue};
use crate::theme::OrbitTheme;

actions!(orbit_ui, [CancelOverlay, ConfirmOverlay]);

const SHEET_LAYER_PRIORITY: usize = 20;
const DIALOG_LAYER_PRIORITY: usize = 30;
const TOAST_LAYER_PRIORITY: usize = 40;

#[derive(Default)]
struct OverlayRegistry {
    hosts: HashMap<WindowId, WeakEntity<OverlayState>>,
}

impl Global for OverlayRegistry {}

impl OverlayRegistry {
    fn register(window_id: WindowId, state: &Entity<OverlayState>, cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
        cx.update_global::<Self, _>(|reg, _| {
            reg.hosts.retain(|_, weak| weak.is_upgradable());
            reg.hosts.insert(window_id, state.downgrade());
        });
    }

    fn get(window_id: WindowId, cx: &App) -> Option<Entity<OverlayState>> {
        cx.try_global::<Self>()?
            .hosts
            .get(&window_id)
            .and_then(WeakEntity::upgrade)
    }
}

struct DialogEntry {
    id: u64,
    builder: DialogBuilder,
    spring: SpringValue,
    last_on_cancel: Option<DialogDecisionHandler>,
    last_on_ok: Option<DialogDecisionHandler>,
    last_on_close: Option<DialogCloseHandler>,
    last_keyboard: bool,
}

struct SheetEntry {
    id: u64,
    builder: SheetBuilder,
    spring: SpringValue,
    focus_handle: FocusHandle,
    last_on_close: Option<SheetCloseHandler>,
}

/// Per-window overlay state managing layered dialogs, slide-over sheets, and auto-hiding toasts.
pub struct OverlayState {
    mounted_by_root: bool,
    next_id: u64,
    dialogs: Vec<DialogEntry>,
    sheet: Option<SheetEntry>,
    toasts: Vec<ToastRecord>,
    clock: MotionClock,
}

impl OverlayState {
    fn new(mounted_by_root: bool) -> Self {
        Self {
            mounted_by_root,
            next_id: 0,
            dialogs: Vec::new(),
            sheet: None,
            toasts: Vec::new(),
            clock: MotionClock::new(),
        }
    }

    /// Attaches (or reuses) the per-window [`OverlayState`] entity for `window`.
    ///
    /// Views that are not wrapped in [`OverlayRoot`] (for instance during incremental migration)
    /// can call this once in their constructor, observe the returned entity, and append
    /// [`OverlayLayer::new`] at the end of `render`.
    pub fn attach(window: &Window, cx: &mut App) -> Entity<Self> {
        let window_id = window.window_handle().window_id();
        if let Some(existing) = OverlayRegistry::get(window_id, cx) {
            return existing;
        }
        let entity = cx.new(|_| Self::new(false));
        OverlayRegistry::register(window_id, &entity, cx);
        entity
    }

    fn alloc_id(&mut self) -> u64 {
        self.next_id = self.next_id.saturating_add(1);
        self.next_id
    }

    fn initial_spring(cx: &App) -> SpringValue {
        let motion = OrbitTheme::try_get(cx)
            .map(|theme| theme.motion)
            .unwrap_or_default();
        if motion.animations == MotionPreference::Off {
            SpringValue::new(1.0, SpringConfig::SNAPPY)
        } else {
            let mut s = SpringValue::new(0.0, motion.resolve_spring());
            s.set_target(1.0);
            s
        }
    }

    fn push_dialog(&mut self, builder: DialogBuilder, cx: &mut Context<Self>) {
        let id = self.alloc_id();
        let spring = Self::initial_spring(cx);
        self.dialogs.push(DialogEntry {
            id,
            builder,
            spring,
            last_on_cancel: None,
            last_on_ok: None,
            last_on_close: None,
            last_keyboard: true,
        });
        cx.notify();
    }

    fn pop_dialog_programmatic(&mut self, cx: &mut Context<Self>) {
        if self.dialogs.pop().is_some() {
            cx.notify();
        }
    }

    fn clear_dialogs_programmatic(&mut self, cx: &mut Context<Self>) {
        if !self.dialogs.is_empty() {
            self.dialogs.clear();
            cx.notify();
        }
    }

    fn dismiss_dialog_by_id(
        entity: &Entity<Self>,
        dialog_id: u64,
        window: &mut Window,
        cx: &mut App,
    ) {
        let handlers = entity.read(cx).dialogs.iter().find(|d| d.id == dialog_id).map(|d| {
            (d.last_on_cancel.clone(), d.last_on_close.clone())
        });
        let Some((on_cancel, on_close)) = handlers else {
            return;
        };
        if let Some(cancel_cb) = on_cancel
            && !cancel_cb(&(), window, cx)
        {
            return;
        }
        let removed = entity.update(cx, |state, cx| {
            let before = state.dialogs.len();
            state.dialogs.retain(|d| d.id != dialog_id);
            let changed = state.dialogs.len() != before;
            if changed {
                cx.notify();
            }
            changed
        });
        if removed && let Some(close_cb) = on_close {
            close_cb(&(), window, cx);
        }
    }

    fn confirm_dialog_by_id(
        entity: &Entity<Self>,
        dialog_id: u64,
        window: &mut Window,
        cx: &mut App,
    ) {
        let handlers = entity.read(cx).dialogs.iter().find(|d| d.id == dialog_id).map(|d| {
            (d.last_on_ok.clone(), d.last_on_close.clone())
        });
        let Some((Some(on_ok), on_close)) = handlers else {
            return;
        };
        if !on_ok(&(), window, cx) {
            return;
        }
        let removed = entity.update(cx, |state, cx| {
            let before = state.dialogs.len();
            state.dialogs.retain(|d| d.id != dialog_id);
            let changed = state.dialogs.len() != before;
            if changed {
                cx.notify();
            }
            changed
        });
        if removed && let Some(close_cb) = on_close {
            close_cb(&(), window, cx);
        }
    }

    fn dismiss_top_overlay(entity: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let top_dialog = entity
            .read(cx)
            .dialogs
            .last()
            .filter(|d| d.last_keyboard)
            .map(|d| d.id);
        if let Some(dialog_id) = top_dialog {
            Self::dismiss_dialog_by_id(entity, dialog_id, window, cx);
            return;
        }
        let sheet_id = entity.read(cx).sheet.as_ref().map(|s| s.id);
        if let Some(sheet_id) = sheet_id {
            Self::dismiss_sheet_by_id(entity, sheet_id, window, cx);
        }
    }

    fn set_sheet(
        &mut self,
        builder: SheetBuilder,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.alloc_id();
        let spring = Self::initial_spring(cx);
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        self.sheet = Some(SheetEntry {
            id,
            builder,
            spring,
            focus_handle,
            last_on_close: None,
        });
        cx.notify();
    }

    fn close_sheet_programmatic(&mut self, cx: &mut Context<Self>) {
        if self.sheet.take().is_some() {
            cx.notify();
        }
    }

    fn dismiss_sheet_by_id(
        entity: &Entity<Self>,
        sheet_id: u64,
        window: &mut Window,
        cx: &mut App,
    ) {
        let on_close = entity.update(cx, |state, cx| {
            if state.sheet.as_ref().is_some_and(|s| s.id == sheet_id) {
                let entry = state.sheet.take();
                cx.notify();
                entry.and_then(|e| e.last_on_close)
            } else {
                None
            }
        });
        if let Some(cb) = on_close {
            cb(&(), window, cx);
        }
    }

    fn push_toast(&mut self, toast: Toast, window: &mut Window, cx: &mut Context<Self>) {
        let seq = self.alloc_id();
        let id = toast
            .id
            .unwrap_or_else(|| ElementId::NamedInteger("orbit-toast".into(), seq));
        let autohide = toast.autohide;
        let duration = toast.duration;

        self.toasts.retain(|existing| existing.id != id);
        self.toasts.push(ToastRecord {
            seq,
            id,
            namespace: toast.namespace,
            variant: toast.variant,
            title: toast.title,
            message: toast.message,
        });
        cx.notify();

        if autohide {
            let weak = cx.entity().downgrade();
            let window_handle = window.window_handle();
            cx.spawn(async move |_this, cx| {
                cx.background_executor().timer(duration).await;
                let _ = window_handle.update(cx, |_, _window, cx| {
                    if let Some(entity) = weak.upgrade() {
                        entity.update(cx, |state, cx| {
                            state.dismiss_toast_seq(seq, cx);
                        });
                    }
                });
            })
            .detach();
        }
    }

    fn dismiss_toast_seq(&mut self, seq: u64, cx: &mut Context<Self>) {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.seq != seq);
        if self.toasts.len() != before {
            cx.notify();
        }
    }

    fn dismiss_toast_id(&mut self, id: &ElementId, cx: &mut Context<Self>) {
        let before = self.toasts.len();
        self.toasts.retain(|t| &t.id != id);
        if self.toasts.len() != before {
            cx.notify();
        }
    }

    fn remove_toasts_by_namespace(&mut self, ns: TypeId, cx: &mut Context<Self>) {
        let before = self.toasts.len();
        self.toasts.retain(|t| t.namespace != Some(ns));
        if self.toasts.len() != before {
            cx.notify();
        }
    }

    fn clear_toasts(&mut self, cx: &mut Context<Self>) {
        if !self.toasts.is_empty() {
            self.toasts.clear();
            cx.notify();
        }
    }
}

/// Top-level GPUI root view wrapping an application's main view and hosting modal dialogs,
/// slide-over sheets, and auto-hiding toast notifications.
pub struct OverlayRoot {
    view: AnyView,
    state: Entity<OverlayState>,
    focus_handle: FocusHandle,
    _state_obs: Subscription,
}

impl OverlayRoot {
    /// Wraps `view` in an `OverlayRoot` and registers it as the overlay host for `window`.
    pub fn new(view: impl Into<AnyView>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let window_id = window.window_handle().window_id();
        let state = if let Some(existing) = OverlayRegistry::get(window_id, cx) {
            existing.update(cx, |s, _| {
                s.mounted_by_root = true;
            });
            existing
        } else {
            let created = cx.new(|_| OverlayState::new(true));
            OverlayRegistry::register(window_id, &created, cx);
            created
        };
        let _state_obs = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            view: view.into(),
            state,
            focus_handle: cx.focus_handle(),
            _state_obs,
        }
    }

    /// Returns the wrapped application root view.
    pub fn view(&self) -> &AnyView {
        &self.view
    }

    /// Returns the underlying [`OverlayState`] entity managed by this root.
    pub fn overlay_state(&self) -> &Entity<OverlayState> {
        &self.state
    }
}

impl Focusable for OverlayRoot {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for OverlayRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let state_for_cancel = self.state.clone();
        let state_for_key = self.state.clone();
        div()
            .id("orbit-overlay-root")
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .key_context("OrbitOverlay")
            .on_action(move |_: &CancelOverlay, window, cx| {
                OverlayState::dismiss_top_overlay(&state_for_cancel, window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let has_mods = event.keystroke.modifiers.control
                    || event.keystroke.modifiers.alt
                    || event.keystroke.modifiers.platform;
                if !has_mods && event.keystroke.key.eq_ignore_ascii_case("escape") {
                    let has_overlay = {
                        let s = state_for_key.read(cx);
                        s.dialogs.last().is_some_and(|d| d.last_keyboard) || s.sheet.is_some()
                    };
                    if has_overlay {
                        window.prevent_default();
                        cx.stop_propagation();
                        OverlayState::dismiss_top_overlay(&state_for_key, window, cx);
                    }
                }
            })
            .child(self.view.clone())
            .child(OverlayLayer::from_root(self.state.clone()))
    }
}

/// Renders the active sheet, dialog, and toast layers for a window's [`OverlayState`].
///
/// Embedded views use [`OverlayLayer::new`], which automatically becomes a no-op if an enclosing
/// [`OverlayRoot`] is already rendering the same window's overlays.
#[derive(IntoElement)]
pub struct OverlayLayer {
    state: Entity<OverlayState>,
    is_root: bool,
}

impl OverlayLayer {
    /// Creates an overlay layer for a non-root host view (no-op if wrapped by [`OverlayRoot`]).
    pub fn new(state: Entity<OverlayState>) -> Self {
        Self {
            state,
            is_root: false,
        }
    }

    fn from_root(state: Entity<OverlayState>) -> Self {
        Self {
            state,
            is_root: true,
        }
    }
}

impl RenderOnce for OverlayLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.is_root && self.state.read(cx).mounted_by_root {
            return div().into_any_element();
        }

        let motion = OrbitTheme::try_get(cx)
            .map(|theme| theme.motion)
            .unwrap_or_default();
        let (sheet_snapshot, dialog_snapshots) = self.state.update(cx, |state, cx| {
            let mut springs: Vec<&mut SpringValue> = Vec::with_capacity(
                usize::from(state.sheet.is_some()) + state.dialogs.len(),
            );
            if let Some(sheet) = state.sheet.as_mut() {
                springs.push(&mut sheet.spring);
            }
            for entry in &mut state.dialogs {
                springs.push(&mut entry.spring);
            }
            state
                .clock
                .tick_with_preference(&mut springs, motion.animations, window, cx);

            let sheet = state.sheet.as_ref().map(|entry| {
                (
                    entry.id,
                    Rc::clone(&entry.builder),
                    entry.spring.value(),
                    entry.focus_handle.clone(),
                )
            });
            let dialogs: Vec<(u64, DialogBuilder, f32)> = state
                .dialogs
                .iter()
                .map(|entry| (entry.id, Rc::clone(&entry.builder), entry.spring.value()))
                .collect();
            (sheet, dialogs)
        });

        let mut layers: Vec<AnyElement> = Vec::new();

        if let Some((sheet_id, builder, progress, sheet_focus)) = sheet_snapshot {
            let sheet = builder(Sheet::new(), window, cx);
            let on_close = sheet.on_close.clone();
            self.state.update(cx, |state, _| {
                if let Some(entry) = state.sheet.as_mut()
                    && entry.id == sheet_id
                {
                    entry.last_on_close = on_close;
                }
            });
            let state_dismiss = self.state.clone();
            let rendered = render_sheet_layer(
                sheet,
                sheet_id,
                progress,
                &sheet_focus,
                Rc::new(move |window, cx| {
                    OverlayState::dismiss_sheet_by_id(&state_dismiss, sheet_id, window, cx);
                }),
                window,
                cx,
            );
            layers.push(
                deferred(rendered)
                    .with_priority(SHEET_LAYER_PRIORITY)
                    .into_any_element(),
            );
        }

        let dialog_count = dialog_snapshots.len();
        for (idx, (dialog_id, builder, progress)) in dialog_snapshots.into_iter().enumerate() {
            let is_top = idx + 1 == dialog_count;
            let dialog = builder(Dialog::new(), window, cx);
            let on_cancel = dialog.on_cancel.clone();
            let on_ok = dialog.on_ok.clone();
            let on_close = dialog.on_close.clone();
            let keyboard = dialog.keyboard;
            self.state.update(cx, |state, _| {
                if let Some(entry) = state.dialogs.iter_mut().find(|d| d.id == dialog_id) {
                    entry.last_on_cancel = on_cancel;
                    entry.last_on_ok = on_ok;
                    entry.last_on_close = on_close;
                    entry.last_keyboard = keyboard;
                }
            });

            let state_dismiss = self.state.clone();
            let state_confirm = self.state.clone();
            let rendered = render_dialog_layer(
                dialog,
                dialog_id,
                progress,
                is_top,
                Rc::new(move |window, cx| {
                    OverlayState::dismiss_dialog_by_id(&state_dismiss, dialog_id, window, cx);
                }),
                Rc::new(move |window, cx| {
                    OverlayState::confirm_dialog_by_id(&state_confirm, dialog_id, window, cx);
                }),
                window,
                cx,
            );
            layers.push(
                deferred(rendered)
                    .with_priority(DIALOG_LAYER_PRIORITY + idx)
                    .into_any_element(),
            );
        }

        let has_toasts = !self.state.read(cx).toasts.is_empty();
        if has_toasts {
            let state_dismiss = self.state.clone();
            let rendered_toasts = {
                let records = &self.state.read(cx).toasts;
                let snapshots: Vec<ToastRecord> = records
                    .iter()
                    .map(|r| ToastRecord {
                        seq: r.seq,
                        id: r.id.clone(),
                        namespace: r.namespace,
                        variant: r.variant,
                        title: r.title.clone(),
                        message: r.message.clone(),
                    })
                    .collect();
                render_toast_stack(
                    &snapshots,
                    Rc::new(move |seq, _window, cx| {
                        state_dismiss.update(cx, |state, cx| {
                            state.dismiss_toast_seq(seq, cx);
                        });
                    }),
                    cx,
                )
            };
            layers.push(
                deferred(rendered_toasts)
                    .with_priority(TOAST_LAYER_PRIORITY)
                    .into_any_element(),
            );
        }

        if layers.is_empty() {
            return div().into_any_element();
        }

        let state_for_cancel = self.state.clone();
        div()
            .id("orbit-overlay-layer")
            .absolute()
            .inset_0()
            .size_full()
            .key_context("OrbitOverlay")
            .on_action(move |_: &CancelOverlay, window, cx| {
                OverlayState::dismiss_top_overlay(&state_for_cancel, window, cx);
            })
            .children(layers)
            .into_any_element()
    }
}

/// Window extension trait for opening and managing modal dialogs, slide-over sheets, and toasts
/// hosted by [`OverlayRoot`] or an attached [`OverlayState`].
pub trait OverlayWindowExt {
    /// Returns `true` if this window has an active [`OverlayRoot`] or attached [`OverlayState`].
    fn has_overlay_host(&self, cx: &App) -> bool;

    /// Opens a modal [`Dialog`] above the window content.
    fn open_dialog(
        &mut self,
        cx: &mut App,
        build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    );

    /// Opens a non-backdrop-dismissible [`AlertDialog`] above the window content.
    fn open_alert_dialog(
        &mut self,
        cx: &mut App,
        build: impl Fn(AlertDialog, &mut Window, &mut App) -> AlertDialog + 'static,
    );

    /// Programmatically closes the top active dialog without invoking `on_cancel` / `on_close`.
    fn close_dialog(&mut self, cx: &mut App);

    /// Programmatically closes every active dialog without invoking `on_cancel` / `on_close`.
    fn close_all_dialogs(&mut self, cx: &mut App);

    /// Returns `true` when at least one dialog is currently mounted in this window.
    fn has_active_dialog(&self, cx: &App) -> bool;

    /// Opens (or replaces) the active slide-over [`Sheet`].
    fn open_sheet(
        &mut self,
        cx: &mut App,
        build: impl Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    );

    /// Programmatically closes the active sheet without invoking `on_close`.
    fn close_sheet(&mut self, cx: &mut App);

    /// Returns `true` when a sheet is currently mounted in this window.
    fn has_active_sheet(&self, cx: &App) -> bool;

    /// Pushes a [`Toast`] notification onto this window's toast stack.
    fn push_toast(&mut self, toast: Toast, cx: &mut App);

    /// Dismisses a single toast matching `id`.
    fn dismiss_toast(&mut self, id: &ElementId, cx: &mut App);

    /// Removes all toasts tagged with marker namespace `T`.
    fn remove_toasts<T: 'static>(&mut self, cx: &mut App);

    /// Clears all active toasts in this window.
    fn clear_toasts(&mut self, cx: &mut App);

    /// Returns snapshots of all currently active toasts in FIFO order.
    fn toasts(&self, cx: &App) -> Vec<ToastSnapshot>;

    /// Dismisses the topmost keyboard-dismissible overlay (dialog first, then sheet), firing
    /// its `on_cancel` / `on_close` callbacks.
    fn dismiss_active_overlay(&mut self, cx: &mut App);
}

impl OverlayWindowExt for Window {
    fn has_overlay_host(&self, cx: &App) -> bool {
        OverlayRegistry::get(self.window_handle().window_id(), cx).is_some()
    }

    fn open_dialog(
        &mut self,
        cx: &mut App,
        build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    ) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.push_dialog(Rc::new(build), cx));
        }
    }

    fn open_alert_dialog(
        &mut self,
        cx: &mut App,
        build: impl Fn(AlertDialog, &mut Window, &mut App) -> AlertDialog + 'static,
    ) {
        let builder: DialogBuilder = Rc::new(move |_dialog, window, cx| {
            build(AlertDialog::new(), window, cx).into_dialog()
        });
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.push_dialog(builder, cx));
        }
    }

    fn close_dialog(&mut self, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.pop_dialog_programmatic(cx));
        }
    }

    fn close_all_dialogs(&mut self, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.clear_dialogs_programmatic(cx));
        }
    }

    fn has_active_dialog(&self, cx: &App) -> bool {
        OverlayRegistry::get(self.window_handle().window_id(), cx)
            .is_some_and(|state| !state.read(cx).dialogs.is_empty())
    }

    fn open_sheet(
        &mut self,
        cx: &mut App,
        build: impl Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    ) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.set_sheet(Rc::new(build), self, cx));
        }
    }

    fn close_sheet(&mut self, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.close_sheet_programmatic(cx));
        }
    }

    fn has_active_sheet(&self, cx: &App) -> bool {
        OverlayRegistry::get(self.window_handle().window_id(), cx)
            .is_some_and(|state| state.read(cx).sheet.is_some())
    }

    fn push_toast(&mut self, toast: Toast, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.push_toast(toast, self, cx));
        }
    }

    fn dismiss_toast(&mut self, id: &ElementId, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.dismiss_toast_id(id, cx));
        }
    }

    fn remove_toasts<T: 'static>(&mut self, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| {
                s.remove_toasts_by_namespace(TypeId::of::<T>(), cx);
            });
        }
    }

    fn clear_toasts(&mut self, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            state.update(cx, |s, cx| s.clear_toasts(cx));
        }
    }

    fn toasts(&self, cx: &App) -> Vec<ToastSnapshot> {
        OverlayRegistry::get(self.window_handle().window_id(), cx)
            .map(|state| state.read(cx).toasts.iter().map(ToastRecord::snapshot).collect())
            .unwrap_or_default()
    }

    fn dismiss_active_overlay(&mut self, cx: &mut App) {
        if let Some(state) = OverlayRegistry::get(self.window_handle().window_id(), cx) {
            OverlayState::dismiss_top_overlay(&state, self, cx);
        }
    }
}
