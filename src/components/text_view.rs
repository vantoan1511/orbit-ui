use std::ops::Range;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, Entity,
    FocusHandle, Focusable, FontStyle, FontWeight, Global, GlobalElementId, IntoElement,
    KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad,
    Pixels, Point, RenderOnce, ShapedLine, SharedString, Style, TextRun, UnderlineStyle, Window, div,
    fill, point, prelude::*, px,
};

use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

/// Global mirror of the currently selected text inside any selectable [`TextView`].
#[derive(Default)]
struct TextSelectionGlobal {
    selected_text: String,
}

impl Global for TextSelectionGlobal {}

/// Inline formatting span inside a parsed Markdown block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { label: String, url: String },
}

impl InlineSpan {
    /// Returns the visible plain text of this inline span.
    pub fn plain_text(&self) -> &str {
        match self {
            Self::Text(s) | Self::Bold(s) | Self::Italic(s) | Self::Code(s) => s,
            Self::Link { label, .. } => label,
        }
    }
}

/// Block-level element produced by the zero-dependency Markdown parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading { level: u8, spans: Vec<InlineSpan> },
    Paragraph { spans: Vec<InlineSpan> },
    ListItem { bullet: String, spans: Vec<InlineSpan> },
    CodeBlock { language: Option<String>, code: String },
    Rule,
}

/// Parses inline Markdown syntax (`**bold**`, `*italic*`, `` `code` ``, `[label](url)`, and
/// backslash escapes) into styled [`InlineSpan`] values without external dependencies.
pub fn parse_inline_spans(input: &str) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut buf = String::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    let flush_text = |buf: &mut String, spans: &mut Vec<InlineSpan>| {
        if !buf.is_empty() {
            spans.push(InlineSpan::Text(std::mem::take(buf)));
        }
    };

    while i < bytes.len() {
        let rest = &input[i..];

        // Backslash escape: render literal next character.
        if rest.starts_with('\\') && i + 1 < bytes.len() {
            let next_rest = &input[i + 1..];
            if let Some(ch) = next_rest.chars().next() {
                buf.push(ch);
                i += 1 + ch.len_utf8();
                continue;
            }
        }

        // Inline code: `...`
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
        {
            flush_text(&mut buf, &mut spans);
            spans.push(InlineSpan::Code(after[..end].to_string()));
            i += 1 + end + 1;
            continue;
        }

        // Bold: **...**
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**")
            && end > 0
        {
            flush_text(&mut buf, &mut spans);
            spans.push(InlineSpan::Bold(after[..end].to_string()));
            i += 2 + end + 2;
            continue;
        }

        // Link: [label](url)
        if let Some(after_open) = rest.strip_prefix('[')
            && let Some(close_bracket) = after_open.find("](")
        {
            let label = &after_open[..close_bracket];
            let after_paren = &after_open[close_bracket + 2..];
            if let Some(close_paren) = after_paren.find(')') {
                let url = &after_paren[..close_paren];
                flush_text(&mut buf, &mut spans);
                spans.push(InlineSpan::Link {
                    label: label.to_string(),
                    url: url.to_string(),
                });
                i += 1 + close_bracket + 2 + close_paren + 1;
                continue;
            }
        }

        // Italic: *...*
        if let Some(after) = rest.strip_prefix('*')
            && !after.starts_with('*')
            && !after.starts_with(' ')
            && let Some(end) = after.find('*')
            && end > 0
        {
            flush_text(&mut buf, &mut spans);
            spans.push(InlineSpan::Italic(after[..end].to_string()));
            i += 1 + end + 1;
            continue;
        }

        if let Some(ch) = rest.chars().next() {
            buf.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    flush_text(&mut buf, &mut spans);
    spans
}

/// Parses lightweight Markdown text (headings, lists, code fences, rules, paragraphs) into
/// [`MarkdownBlock`] values.
pub fn parse_markdown_blocks(input: &str) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = input.lines().collect();
    let mut idx = 0;

    while idx < lines.len() {
        let raw = lines[idx];
        let trimmed = raw.trim();

        if trimmed.is_empty() {
            idx += 1;
            continue;
        }

        // Fenced code block ```lang
        if let Some(fence_rest) = trimmed.strip_prefix("```") {
            let language = {
                let lang = fence_rest.trim();
                if lang.is_empty() {
                    None
                } else {
                    Some(lang.to_string())
                }
            };
            idx += 1;
            let mut code_lines = Vec::new();
            while idx < lines.len() && !lines[idx].trim().starts_with("```") {
                code_lines.push(lines[idx]);
                idx += 1;
            }
            if idx < lines.len() {
                idx += 1;
            }
            blocks.push(MarkdownBlock::CodeBlock {
                language,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Horizontal rule
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            blocks.push(MarkdownBlock::Rule);
            idx += 1;
            continue;
        }

        // Headings (# .. ###)
        let hash_count = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hash_count)
            && trimmed.as_bytes().get(hash_count) == Some(&b' ')
        {
            let content = trimmed[hash_count + 1..].trim();
            blocks.push(MarkdownBlock::Heading {
                level: hash_count as u8,
                spans: parse_inline_spans(content),
            });
            idx += 1;
            continue;
        }

        // Unordered list item (- / * / +)
        if let Some(item_text) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            blocks.push(MarkdownBlock::ListItem {
                bullet: "•".to_string(),
                spans: parse_inline_spans(item_text.trim()),
            });
            idx += 1;
            continue;
        }

        // Ordered list item (1. ...)
        let digit_count = trimmed.bytes().take_while(u8::is_ascii_digit).count();
        if digit_count > 0 && trimmed[digit_count..].starts_with(". ") {
            let bullet = format!("{}.", &trimmed[..digit_count]);
            let item_text = trimmed[digit_count + 2..].trim();
            blocks.push(MarkdownBlock::ListItem {
                bullet,
                spans: parse_inline_spans(item_text),
            });
            idx += 1;
            continue;
        }

        // Paragraph: join consecutive plain lines until blank/block boundary
        let mut para = vec![trimmed];
        idx += 1;
        while idx < lines.len() {
            let next = lines[idx].trim();
            if next.is_empty()
                || next.starts_with("```")
                || next.starts_with('#')
                || next.starts_with("- ")
                || next.starts_with("* ")
                || next.starts_with("+ ")
                || next == "---"
                || next == "***"
                || next == "___"
            {
                break;
            }
            para.push(next);
            idx += 1;
        }
        blocks.push(MarkdownBlock::Paragraph {
            spans: parse_inline_spans(&para.join(" ")),
        });
    }

    blocks
}

fn spans_to_plain_text(spans: &[InlineSpan]) -> String {
    let mut out = String::new();
    for span in spans {
        out.push_str(span.plain_text());
    }
    out
}

/// Extracts copyable plain text from parsed [`MarkdownBlock`]s.
pub fn plain_text_from_blocks(blocks: &[MarkdownBlock]) -> String {
    let mut parts = Vec::with_capacity(blocks.len());
    for block in blocks {
        match block {
            MarkdownBlock::Heading { spans, .. } | MarkdownBlock::Paragraph { spans } => {
                parts.push(spans_to_plain_text(spans));
            }
            MarkdownBlock::ListItem { bullet, spans } => {
                parts.push(format!("{bullet} {}", spans_to_plain_text(spans)));
            }
            MarkdownBlock::CodeBlock { code, .. } => parts.push(code.clone()),
            MarkdownBlock::Rule => {}
        }
    }
    parts.join("\n")
}

/// Keyed selection state stored per selectable [`TextView`].
struct TextViewSelectionState {
    focus_handle: FocusHandle,
    plain_text: String,
    selected_range: Range<usize>,
    drag_anchor: Option<usize>,
    is_dragging: bool,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
}

impl TextViewSelectionState {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            plain_text: String::new(),
            selected_range: 0..0,
            drag_anchor: None,
            is_dragging: false,
            last_layout: None,
            last_bounds: None,
        }
    }

    fn sync_plain_text(&mut self, text: &str) {
        if self.plain_text != text {
            self.plain_text = text.to_string();
            let len = self.plain_text.len();
            self.selected_range = self.selected_range.start.min(len)..self.selected_range.end.min(len);
        }
    }

    fn index_for_position(&self, pos: Point<Pixels>) -> usize {
        if self.plain_text.is_empty() {
            return 0;
        }
        if let (Some(bounds), Some(layout)) = (self.last_bounds, self.last_layout.as_ref()) {
            let local_x = pos.x - bounds.left();
            if local_x <= px(0.0) {
                return 0;
            }
            let raw = layout.closest_index_for_x(local_x);
            return clamp_char_boundary(&self.plain_text, raw);
        }
        if let Some(bounds) = self.last_bounds {
            let width = f32::from(bounds.size.width).max(1.0);
            let ratio = ((f32::from(pos.x - bounds.left())) / width).clamp(0.0, 1.0);
            let approx = (ratio * self.plain_text.len() as f32).round() as usize;
            return clamp_char_boundary(&self.plain_text, approx);
        }
        0
    }

    fn selected_slice(&self) -> &str {
        let start = clamp_char_boundary(&self.plain_text, self.selected_range.start);
        let end = clamp_char_boundary(&self.plain_text, self.selected_range.end.max(start));
        &self.plain_text[start..end]
    }

    fn publish_global_selection(&self, cx: &mut Context<Self>) {
        let text = self.selected_slice().to_string();
        cx.set_global(TextSelectionGlobal {
            selected_text: text,
        });
    }

    fn on_mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        if event.click_count >= 2 {
            self.selected_range = 0..self.plain_text.len();
            self.drag_anchor = None;
            self.is_dragging = false;
            self.publish_global_selection(cx);
            cx.notify();
            return;
        }
        let idx = self.index_for_position(event.position);
        self.drag_anchor = Some(idx);
        self.selected_range = idx..idx;
        self.is_dragging = true;
        self.publish_global_selection(cx);
        cx.notify();
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_dragging {
            return;
        }
        if event.pressed_button != Some(MouseButton::Left) {
            self.is_dragging = false;
            return;
        }
        let Some(anchor) = self.drag_anchor else {
            return;
        };
        let idx = self.index_for_position(event.position);
        self.selected_range = anchor.min(idx)..anchor.max(idx);
        self.publish_global_selection(cx);
        cx.notify();
    }

    fn on_mouse_up(&mut self, event: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_dragging {
            return;
        }
        if let Some(anchor) = self.drag_anchor {
            let idx = self.index_for_position(event.position);
            self.selected_range = anchor.min(idx)..anchor.max(idx);
        }
        self.is_dragging = false;
        self.publish_global_selection(cx);
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let mods = event.keystroke.modifiers;
        let primary = mods.control || mods.platform;
        if !primary || mods.alt {
            return;
        }
        match event.keystroke.key.as_str() {
            "c" => {
                let selected = self.selected_slice();
                if !selected.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(selected.to_string()));
                    cx.stop_propagation();
                }
            }
            "a" => {
                self.selected_range = 0..self.plain_text.len();
                self.publish_global_selection(cx);
                cx.stop_propagation();
                cx.notify();
            }
            _ => {}
        }
    }
}

impl Focusable for TextViewSelectionState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn clamp_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Custom single-paragraph GPUI element for pixel-accurate drag selection & highlight painting.
struct SelectableParagraphElement {
    state: Entity<TextViewSelectionState>,
    spans: Vec<InlineSpan>,
    theme: OrbitTheme,
}

impl SelectableParagraphElement {
    fn shape(&self, window: &Window) -> ShapedLine {
        let base_style = window.text_style();
        let font_size = base_style.font_size.to_pixels(window.rem_size());
        let mut full_text = String::new();
        let mut runs = Vec::with_capacity(self.spans.len());

        for span in &self.spans {
            let text = span.plain_text();
            if text.is_empty() {
                continue;
            }
            full_text.push_str(text);
            let mut font = base_style.font();
            let mut color = base_style.color;
            let mut bg = None;
            let mut underline = None;

            match span {
                InlineSpan::Text(_) => {}
                InlineSpan::Bold(_) => font.weight = FontWeight::SEMIBOLD,
                InlineSpan::Italic(_) => font.style = FontStyle::Italic,
                InlineSpan::Code(_) => {
                    font = self.theme.typography.mono_font(FontWeight::NORMAL);
                    color = self.theme.text.primary.into();
                    bg = Some(
                        rgba_hex(
                            if self.theme.is_dark { 0xffffff } else { 0x0f172a },
                            0.10,
                        )
                        .into(),
                    );
                }
                InlineSpan::Link { .. } => {
                    color = self.theme.accent.accent.into();
                    underline = Some(UnderlineStyle {
                        thickness: px(1.0),
                        color: Some(self.theme.accent.accent.into()),
                        wavy: false,
                    });
                }
            }

            runs.push(TextRun {
                len: text.len(),
                font,
                color,
                background_color: bg,
                underline,
                strikethrough: None,
            });
        }

        if runs.is_empty() {
            runs.push(TextRun {
                len: full_text.len(),
                font: base_style.font(),
                color: base_style.color,
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }

        window
            .text_system()
            .shape_line(SharedString::from(full_text), font_size, &runs, None)
    }
}

struct SelectableParagraphPrepaint {
    selection_quad: Option<PaintQuad>,
}

impl Element for SelectableParagraphElement {
    type RequestLayoutState = ShapedLine;
    type PrepaintState = SelectableParagraphPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let shaped = self.shape(window);
        let mut style = Style::default();
        style.size.width = shaped.width.into();
        style.min_size.width = shaped.width.into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), shaped)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        shaped: &mut Self::RequestLayoutState,
        _window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let selected_range = self.state.read(cx).selected_range.clone();
        let selection_quad = if !selected_range.is_empty() {
            let x0 = shaped.x_for_index(selected_range.start);
            let x1 = shaped.x_for_index(selected_range.end);
            Some(fill(
                Bounds::from_corners(
                    point(bounds.left() + x0, bounds.top()),
                    point(bounds.left() + x1, bounds.bottom()),
                ),
                self.theme.accent.selection,
            ))
        } else {
            None
        };

        SelectableParagraphPrepaint { selection_quad }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        shaped: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(quad) = prepaint.selection_quad.take() {
            window.paint_quad(quad);
        }
        let line_height = window.line_height();
        let _ = shaped.paint(
            bounds.origin,
            line_height,
            gpui::TextAlign::Left,
            None,
            window,
            cx,
        );

        let shaped_clone = shaped.clone();
        self.state.update(cx, |st, _| {
            st.last_bounds = Some(bounds);
            st.last_layout = Some(shaped_clone);
        });
    }
}

/// Zero-dependency plain-text and Markdown renderer with optional mouse-drag selection and
/// `Ctrl+C` clipboard copy.
#[derive(IntoElement)]
pub struct TextView {
    id: ElementId,
    source: SharedString,
    is_markdown: bool,
    selectable: bool,
}

impl TextView {
    /// Creates a Markdown [`TextView`].
    pub fn markdown(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: text.into(),
            is_markdown: true,
            selectable: false,
        }
    }

    /// Creates a plain-text [`TextView`].
    pub fn plain(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: text.into(),
            is_markdown: false,
            selectable: false,
        }
    }

    /// Enables mouse-drag selection and `Ctrl+C` / `Cmd+C` clipboard copy.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Returns the currently selected text across any selectable [`TextView`].
    pub fn selected_text(cx: &App) -> String {
        cx.try_global::<TextSelectionGlobal>()
            .map(|g| g.selected_text.clone())
            .unwrap_or_default()
    }

    /// Clears the global [`TextView`] text selection.
    pub fn clear_selection(cx: &mut App) {
        cx.set_global(TextSelectionGlobal::default());
    }
}

fn render_inline_spans_row(spans: &[InlineSpan], theme: &OrbitTheme) -> AnyElement {
    let mut row = div().flex().flex_wrap().items_baseline().gap(px(0.0));
    for (idx, span) in spans.iter().enumerate() {
        let child: AnyElement = match span {
            InlineSpan::Text(s) => div().child(s.clone()).into_any_element(),
            InlineSpan::Bold(s) => div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text.primary)
                .child(s.clone())
                .into_any_element(),
            InlineSpan::Italic(s) => div().italic().child(s.clone()).into_any_element(),
            InlineSpan::Code(s) => div()
                .font(theme.typography.mono_font(FontWeight::NORMAL))
                .px(px(4.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(rgba_hex(
                    if theme.is_dark { 0xffffff } else { 0x0f172a },
                    0.10,
                ))
                .text_color(theme.text.primary)
                .child(s.clone())
                .into_any_element(),
            InlineSpan::Link { label, url } => {
                let target_url = url.clone();
                div()
                    .id(SharedString::from(format!("text-view-link-{idx}")))
                    .text_color(theme.accent.accent)
                    .underline()
                    .cursor_pointer()
                    .on_click(move |_, _, cx| {
                        cx.open_url(&target_url);
                    })
                    .child(label.clone())
                    .into_any_element()
            }
        };
        row = row.child(child);
    }
    row.into_any_element()
}

fn render_markdown_block(block: &MarkdownBlock, theme: &OrbitTheme) -> AnyElement {
    match block {
        MarkdownBlock::Heading { level, spans } => {
            let step = match level {
                1 => theme.typography.size_xl,
                2 => theme.typography.size_lg,
                _ => theme.typography.size_sm,
            };
            apply_text_step(div(), step)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text.primary)
                .pt(px(4.0))
                .child(render_inline_spans_row(spans, theme))
                .into_any_element()
        }
        MarkdownBlock::Paragraph { spans } => apply_text_step(div(), theme.typography.size_sm)
            .text_color(theme.text.secondary)
            .child(render_inline_spans_row(spans, theme))
            .into_any_element(),
        MarkdownBlock::ListItem { bullet, spans } => div()
            .flex()
            .items_start()
            .gap(px(8.0))
            .pl(px(6.0))
            .child(
                apply_text_step(div(), theme.typography.size_sm)
                    .text_color(theme.text.muted)
                    .flex_shrink_0()
                    .child(bullet.clone()),
            )
            .child(
                apply_text_step(div(), theme.typography.size_sm)
                    .flex_1()
                    .min_w_0()
                    .text_color(theme.text.secondary)
                    .child(render_inline_spans_row(spans, theme)),
            )
            .into_any_element(),
        MarkdownBlock::CodeBlock { code, .. } => div()
            .w_full()
            .p(px(10.0))
            .rounded(theme.control_radius())
            .bg(rgba_hex(
                if theme.is_dark { 0x000000 } else { 0x0f172a },
                if theme.is_dark { 0.28 } else { 0.06 },
            ))
            .border_1()
            .border_color(theme.control_border())
            .font(theme.typography.mono_font(FontWeight::NORMAL))
            .text_xs()
            .text_color(theme.text.primary)
            .child(code.clone())
            .into_any_element(),
        MarkdownBlock::Rule => div()
            .w_full()
            .h(px(1.0))
            .my(px(4.0))
            .bg(theme.border.default)
            .into_any_element(),
    }
}

impl RenderOnce for TextView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let blocks = if self.is_markdown {
            parse_markdown_blocks(self.source.as_ref())
        } else {
            vec![MarkdownBlock::Paragraph {
                spans: vec![InlineSpan::Text(self.source.to_string())],
            }]
        };
        let plain_text = plain_text_from_blocks(&blocks);

        if !self.selectable {
            let mut container = div().id(self.id).flex().flex_col().gap(px(8.0));
            for block in &blocks {
                container = container.child(render_markdown_block(block, &theme));
            }
            return container.into_any_element();
        }

        let state = window.use_keyed_state(self.id.clone(), cx, |_window, cx| {
            TextViewSelectionState::new(cx)
        });
        state.update(cx, |st, _| st.sync_plain_text(&plain_text));
        let focus_handle = state.read(cx).focus_handle.clone();

        // Single-paragraph inline fast path: pixel-accurate ShapedLine drag selection.
        let single_spans = match blocks.as_slice() {
            [MarkdownBlock::Paragraph { spans }] => Some(spans.clone()),
            _ => None,
        };

        let body: AnyElement = if let Some(spans) = single_spans {
            SelectableParagraphElement {
                state: state.clone(),
                spans,
                theme: theme.clone(),
            }
            .into_any_element()
        } else {
            let mut col = div().w_full().flex().flex_col().gap(px(8.0));
            for block in &blocks {
                col = col.child(render_markdown_block(block, &theme));
            }
            let state_bounds = state.clone();
            col.on_children_prepainted(move |children_bounds, _window, cx| {
                if let (Some(first), Some(last)) = (children_bounds.first(), children_bounds.last())
                {
                    let combined = Bounds::from_corners(
                        point(
                            first.left().min(last.left()),
                            first.top().min(last.top()),
                        ),
                        point(
                            first.right().max(last.right()),
                            first.bottom().max(last.bottom()),
                        ),
                    );
                    state_bounds.update(cx, |st, _| {
                        st.last_bounds = Some(combined);
                        st.last_layout = None;
                    });
                }
            })
            .into_any_element()
        };

        let state_down = state.clone();
        let state_move = state.clone();
        let state_up = state.clone();
        let state_key = state.clone();

        div()
            .id(self.id)
            .track_focus(&focus_handle)
            .cursor(CursorStyle::IBeam)
            .w_full()
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                state_down.update(cx, |st, cx| st.on_mouse_down(event, window, cx));
            })
            .on_mouse_move(move |event, window, cx| {
                state_move.update(cx, |st, cx| st.on_mouse_move(event, window, cx));
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                state_up.update(cx, |st, cx| st.on_mouse_up(event, window, cx));
            })
            .on_key_down(move |event, window, cx| {
                state_key.update(cx, |st, cx| st.on_key_down(event, window, cx));
            })
            .child(body)
            .into_any_element()
    }
}
