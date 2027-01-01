# Spec: Orbit UI Component Showcase Gallery

## 1. Intent & Problem Statement
- **User Intent**: Enhance the `orbit-ui` gallery view with a categorized sidebar listing available components, where each page presents basic usage, interactive examples, variants, and reference documentation inspired by PrimeVue's component showcase pages.
- **Problem**: The current [examples/gallery.rs](file:///d:/Projects/orbit-ui/examples/gallery.rs) stacks all components (`Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, `Tooltip`) and theme tokens (`Colors`, `Spacing`, `Typography`) into a single flat scrolling page (`960×760`). As components grow, developers cannot quickly jump to a component, inspect individual variants/states in isolation, copy idiomatic Rust usage snippets, or look up builder APIs without reading source files.
- **Target Outcome**: Running `cargo run --example gallery` launches a polished 3-pane PrimeVue-inspired GPUI documentation showcase (`1280×820`) with:
  1. A persistent **Top Bar** (brand identity, theme mode indicator, Noir Dark/Light toggle).
  2. A **Left Categorized Sidebar** with live `SearchInput` filtering covering `Overview`, `Foundations` (`Colors`, `Spacing`, `Typography`), and all 7 individual component pages (`Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, `Tooltip`).
  3. A **Center Scrollable Showcase** with breadcrumb, title/description, `orbit_ui::Tabs` (`Examples` | `API`), Hero Preview card (`PREVIEW` badge + `<>` collapsible Rust snippet + `Copy`), always-visible copyable `Usage` snippets, interactive variant/state example cards, and structured `API` props/enum tables.
  4. A **Right "On This Page" TOC Rail** that dynamically reflects the active page + tab and scrolls the center viewport directly to the clicked section.

---

## 2. User Experience & Interactions

### Approved 3-Pane Showcase Scenes

#### Scene 1 — Component Page (`Examples` Tab, Default `1280×820`)
```text
+---------------------------------------------------------------------------------------------------+
| [TOP BAR: bg_panel, border_b border.default, h=48px]                                              |
|  ● Orbit UI  [Badge: v0.1.0]                             [Badge: Noir Dark]  [Button: Light (T)]  |
+----------------------+------------------------------------------------------+---------------------+
| [LEFT SIDEBAR]       | [CENTER SHOWCASE: bg_app, overflow_y_scroll]         | [RIGHT TOC RAIL]    |
| bg_sidebar, w=236px  | (Direct children indexed for ScrollHandle jumps)     | bg_app, w=196px     |
| border_r border.def  |                                                      | border_l subtle     |
|                      |  COMPONENTS  ▸  ACTIONS                              |                     |
| [SearchInput (Sm)]   |  Button                                              |  ON THIS PAGE       |
| | Search filter... / |  Interactive action control styled with Orbit Noir   |  │ Overview Preview |
|                      |  tokens, variants, sizes, loading, and shortcuts.    |    Usage            |
| OVERVIEW             |                                                      |    Examples         |
|   Overview           |  [Tabs: Underline]  Examples   API                   |      Basic          |
|                      |  ──────────────────════════════────────────────────  |      Variants       |
| FOUNDATIONS          |                                                      |      Sizes          |
|   Colors & Surfaces  |  +--[HERO PREVIEW CARD: style_card]---------------+  |      States         |
|   Spacing & Radii    |  |                                                |  |      Shortcuts      |
|   Typography         |  |   [Primary]  [Secondary]  [Ghost]  [Danger]    |  |                     |
|                      |  |                                                |  |                     |
| COMPONENTS           |  |  [Badge: PREVIEW]             [<>] [Copy]      |  |                     |
| > Button         <-- |  +------------------------------------------------+  |                     |
|   Input              |                                                      |                     |
|   SearchInput        |  Usage                                               |                     |
|   Badge              |  +--[CODE BLOCK: bg_panel, mono_font]-------------+  |                     |
|   StatusDot          |  | use orbit_ui::{Button, ButtonVariant};  [Copy] |  |                     |
|   Tabs               |  +------------------------------------------------+  |                     |
|   Tooltip            |  +--[CODE BLOCK: bg_panel, mono_font]-------------+  |                     |
|                      |  | Button::new("apply", "Apply Manifest")  [Copy] |  |                     |
|                      |  +------------------------------------------------+  |                     |
|                      |                                                      |                     |
|                      |  Examples                                            |                     |
|                      |  Variants                                            |                     |
|                      |  Four semantic hierarchy variants...                 |                     |
|                      |  +--[EXAMPLE CARD: style_card]--------------------+  |                     |
|                      |  |   [Primary]  [Secondary]  [Ghost]  [Danger]    |  |                     |
|                      |  |  [Badge: PREVIEW]             [<>] [Copied ✓]  |  |                     |
|                      |  +------------------------------------------------+  |                     |
|                      |  | // Expanded when <> is toggled on (bg_panel)   |  |                     |
|                      |  | Button::new("p", "Primary")                    |  |                     |
|                      |  |     .variant(ButtonVariant::Primary)           |  |                     |
|                      |  +------------------------------------------------+  |                     |
+----------------------+------------------------------------------------------+---------------------+
```

#### Scene 2 — Component Page (`API` Tab Active)
```text
+----------------------+------------------------------------------------------+---------------------+
| [LEFT SIDEBAR]       |  COMPONENTS  ▸  ACTIONS                              |  ON THIS PAGE       |
| (unchanged, scroll   |  Button                                              |  │ Props & Builders |
|  position preserved) |  Interactive action control styled with Orbit Noir…  |    Enums & Types    |
|                      |                                                      |    Style Helpers    |
| > Button         <-- |  [Tabs: Underline]  Examples   API                   |                     |
|   Input              |  ──────────────────────────────════────────────────  |                     |
|   ...                |                                                      |                     |
|                      |  Props & Builders                                    |                     |
|                      |  +--[API TABLE: style_card, mono_font]------------+  |                     |
|                      |  | Method          | Signature        | Default   |  |                     |
|                      |  |-----------------|------------------|---------- |  |                     |
|                      |  | variant(...)    | ButtonVariant    | Secondary |  |                     |
|                      |  | size(...)       | ButtonSize       | Md        |  |                     |
|                      |  | disabled(...)   | bool             | false     |  |                     |
|                      |  | loading(...)    | bool             | false     |  |                     |
|                      |  | shortcut_hint() | Into<SharedStr>  | None      |  |                     |
|                      |  | tooltip(...)    | Tooltip          | None      |  |                     |
|                      |  | on_click(...)   | ClickHandler     | None      |  |                     |
|                      |  +------------------------------------------------+  |                     |
+----------------------+------------------------------------------------------+---------------------+
```

#### Scene 3 — Sidebar Filtering & Empty Match State
```text
+----------------------+    +----------------------+
| [SearchInput (Sm)]   |    | [SearchInput (Sm)]   |
| | Search  tab    [×] |    | | Search  xyz    [×] |
|                      |    |                      |
| COMPONENTS           |    | No components match  |
|   Tabs               |    | "xyz".               |
|                      |    |                      |
| (Empty categories    |    | [Button: Clear]      |
|  hidden while filter |    |                      |
|  is active)          |    |                      |
+----------------------+    +----------------------+
```

#### Scene 4 — `Overview` Landing Page & `Foundations` Pages
- **Overview**: Clickable summary cards grouped into `Foundations (3)` and `Components (7)`. Clicking any card navigates directly to that page (same action as clicking the sidebar item).
- **Foundations (`Colors`, `Spacing`, `Typography`)**: Follow the exact same page shell (Breadcrumb, Title/Description, `Examples` | `API` tabs, interactive visual previews for surfaces/accents/semantics/spacing rulers/typography scale + tabular numerals, copyable `Usage` snippets, and Token struct `API` tables).

### Interaction Flow & Verified Runtime Consumers
1. **Sidebar Navigation**: Clicking a sidebar entry sets `active_page`, resets `active_tab` to `PageTab::Examples`, clears `expanded_snippets` / `active_toc_id` to the first section, and resets `content_scroll` offset to `Point::default()` while preserving `sidebar_scroll`.
2. **Sidebar Live Filter (`SearchInput` + `/` shortcut)**: Observing `sidebar_search_state` triggers live case-insensitive filtering across page title, category, description, and keywords. Empty categories are omitted; zero matches render an empty state with a `Clear` button that clears `sidebar_search_state`. Pressing `/` when no text input is focused focuses `sidebar_search_state`; pressing `Escape` when `sidebar_search_state` is focused clears or blurs it.
3. **Theme Polarity Toggle (`Button` + `T` shortcut)**: Clicking the top bar button — or pressing `T` when no text input is focused — toggles `OrbitTheme` between Noir Dark and Noir Light via `orbit_ui::set_theme`.
4. **Page Tab Switching (`orbit_ui::Tabs`, `TabVariant::Underline`)**: Switching between `Examples` and `API` updates `active_tab`, swaps the center sections + Right TOC entries, and resets `content_scroll` to top.
5. **Code Preview Toggle (`<>`)**: Clicking `<>` on any Hero or Example card toggles that card's `snippet_id` in `expanded_snippets: HashSet<SharedString>` without resetting scroll position.
6. **Clipboard Copy (`Copy` -> `Copied ✓`)**: Clicking `Copy` writes the snippet string via `cx.write_to_clipboard(ClipboardItem::new_string(...))`, sets transient feedback keyed by `(snippet_id, copy_seq)`, and schedules a 1.5s reset guarded by `copy_seq`.
7. **Right Rail "On This Page" Jump**: Clicking any TOC entry sets `active_toc_id` and calls `content_scroll.scroll_to_top_of_item(entry.child_index)` (direct child of the `track_scroll` container).

### Component & Token Strategy
- **Orbit UI Components Reused**: `Button` (`Primary`, `Secondary`, `Ghost`, `Danger`, `Sm`, `Md`, `loading`, `disabled`, `shortcut_hint`, `tooltip`), `Input`, `SearchInput`, `Badge` (`Soft`, `Outline`, `Inline`, `with_dot`, `tabular`), `StatusDot` (`size`, `pulse_ring`), `Tabs` (`Underline`, `Segmented`, `TabItem`), `Tooltip` (`new`, `truncated`, `shortcut`, `monospace`, `tooltip_view`).
- **Orbit Theme Tokens Used**: `surface.{bg_app, bg_sidebar, bg_panel, bg_card, bg_elevated, bg_hover, bg_active}`, `border.{default, subtle, strong, card}`, `text.{primary, secondary, muted, disabled}`, `accent.{accent, soft, selection}`, `spacing.{xs, sm, md, lg, xl}`, `radius.{control, card, pill}`, `typography.{ui_font, tabular_ui_font, mono_font, size_xl..size_3xs}`.
- **Zero New Dependencies**: Pure `gpui` (`gpui-pre 0.3.14`), `gpui_platform`, and `orbit_ui`. `Cargo.toml` remains unchanged so [cargo_isolation.rs](file:///d:/Projects/orbit-ui/src/tests/cargo_isolation.rs) passes untouched.

---

## 3. Contract-First Boundaries

### Gallery Catalog & State Contracts (in `examples/gallery/`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    Overview,
    Colors,
    Spacing,
    Typography,
    Button,
    Input,
    SearchInput,
    Badge,
    StatusDot,
    Tabs,
    Tooltip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatalogGroup {
    Overview,
    Foundations,
    Components,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PageTab {
    #[default]
    Examples,
    Api,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: PageId,
    pub group: CatalogGroup,
    pub breadcrumb_section: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub keywords: &'static [&'static str],
    pub supports_api_tab: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TocItem {
    pub id: &'static str,
    pub label: &'static str,
    pub child_index: usize,
    pub indent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiRow {
    pub name: &'static str,
    pub signature: &'static str,
    pub default_value: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiSection {
    pub id: &'static str,
    pub title: &'static str,
    pub rows: &'static [ApiRow],
}
```

### Layout, Concurrency & Lifecycle Invariants
1. **Scroll Container & TOC Child-Index Coupling Invariant**:
   - The center pane's `div().id("gallery-content-scroll").overflow_y_scroll().track_scroll(&self.content_scroll)` MUST place every TOC-targetable section as a **direct child** whose 0-based index exactly equals `TocItem::child_index`.
   - Unit tests MUST verify that for every `(PageId, PageTab)`, `toc_items(page, tab)` produces strictly increasing `child_index` values matching the rendered direct child count, and that `Overview` omits the `API` tab cleanly (`supports_api_tab == false`).
2. **Scroll & Focus Stability Invariant**:
   - `sidebar_scroll` and `content_scroll` are independent `ScrollHandle` fields on `GalleryView`.
   - Interactive mutations within a page (clicking demo buttons, toggling `is_loading`, typing in demo inputs, switching demo tabs, toggling `<>` code visibility, clicking `Copy`) MUST NOT call `content_scroll.set_offset(...)` or steal focus.
   - Navigating to a different `PageId` or switching `PageTab` MUST reset `content_scroll.set_offset(Point::default())` and reset `active_toc_id` to the first TOC entry for that view.
3. **Shortcut-vs-Input Focus Guard Invariant**:
   - Because `orbit_ui::Input` does not stop `KeyDownEvent` propagation in `src/components/input.rs`, `GalleryView`'s root `.on_key_down` handler MUST check `!self.is_any_input_focused(window, cx)` before acting on `/` or `t` shortcuts, so typing `"tabs"` or `"foo/bar"` inside any `Input` or `SearchInput` never hijacks focus or toggles the theme.
4. **Clipboard Copy Feedback Concurrency Invariant**:
   - Rapid clicks on multiple `Copy` buttons increment a monotonic `copy_feedback_seq: u64`.
   - The 1.5s background timer clears `copied_snippet` ONLY when `copied_snippet` still matches `seq`, preventing an older timer from prematurely clearing a newer `"Copied ✓"` indicator.
   - Navigating to another page clears `copied_snippet` so stale badges do not linger.
5. **Clippy & Crate Isolation Invariant**:
   - Zero `.unwrap()` or `.expect()` calls anywhere in `examples/gallery/**` (enforced by `[lints.clippy]` in `Cargo.toml`).
   - Zero changes to `src/` public API or `Cargo.toml` dependencies.

---

## 4. Scope Boundaries
- **In Scope (v1)**:
  - Refactoring `examples/gallery.rs` into a clean multi-module example crate at `examples/gallery/` (`main.rs`, `catalog.rs`, `chrome.rs`, `snippets.rs`, `pages/mod.rs`, `pages/overview.rs`, `pages/foundations.rs`, `pages/components.rs`, `tests.rs`) so `cargo run --example gallery` continues to work identically.
  - 3-pane PrimeVue-style showcase shell (`1280×820` default window): Top Bar, Left Sidebar with live `SearchInput` filter, Center Showcase with `Examples` | `API` tabs, and Right `"On This Page"` TOC rail.
  - Dedicated pages for `Overview`, `Colors & Surfaces`, `Spacing & Radii`, `Typography`, `Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, and `Tooltip`.
  - Every component and foundation page includes: Breadcrumb, Title + Description, `Examples` | `API` tabs, Hero Preview card (`PREVIEW` + `<>` + `Copy`), always-visible copyable `Usage` code blocks, multiple interactive variant/size/state example cards, and a structured `API` props/types/helpers reference tab.
  - Real runtime wiring for `/` (focus sidebar search), `T` (toggle Noir Dark/Light theme), `Copy` (GPUI `ClipboardItem::new_string` + sequence-guarded `"Copied ✓"` feedback), and Right TOC clicks (`ScrollHandle::scroll_to_top_of_item`).
  - Unit & GPUI headless view tests (`cargo test --example gallery`) covering catalog filtering, TOC index alignment, navigation & tab switching, code toggle, clipboard copy, and shortcut focus guard.
- **Out of Scope (Non-Goals)**:
  - Adding new library components to `src/components/` (this task enhances the gallery showcase only).
  - External syntax-highlighting crates (e.g., `syntect`/`tree-sitter`) — code blocks use clean monospace styling (`theme.typography.mono_font`) with Orbit tokens to preserve zero extra dependencies.
  - Resizable drag-sashes between panes or persistent user preferences saved to disk.
  - Responsive narrow-window drawer collapse animations (clean fixed sidebar/TOC widths with sensible `min_w` / `flex_1 min_w_0` center clipping are sufficient for v1).

---

## 5. Design Trade-offs, Failure Modes & Slicing
- **Blast Radius & Reuse/Delete**:
  - Blast radius is strictly isolated to `examples/gallery*` (zero modifications to `src/` or `Cargo.toml`).
  - Replaces monolithic [examples/gallery.rs](file:///d:/Projects/orbit-ui/examples/gallery.rs) with `examples/gallery/` submodules; preserves all existing demo content (surfaces, semantics, spacing rulers, typography scale, interactive controls) reorganized into their dedicated pages.
- **Chosen Trade-off**:
  - **Example directory (`examples/gallery/main.rs` + modules) vs. single 2,000-line `examples/gallery.rs`**: Choosing Cargo's native multi-file example layout keeps each concern (`catalog`, `chrome`, `snippets`, `pages`) small, readable, and directly unit-testable via `cargo test --example gallery`, while keeping `cargo run --example gallery` unchanged.
  - **Direct-child `ScrollHandle::scroll_to_top_of_item(ix)` vs. manual Y-offset tracking**: Direct-child indexing is native to `gpui-pre 0.3.14` and avoids brittle manual height measurements across font sizes or expanded code blocks.
- **Failure Modes & Rollback**:
  - *Failure mode 1: Typing `t` or `/` in a demo `Input` accidentally triggers global shortcuts* → Mitigated by `is_any_input_focused(window, cx)` check + dedicated GPUI test.
  - *Failure mode 2: TOC click jumps to wrong section or out-of-bounds index* → Mitigated by deriving TOC entries and rendered section children from a shared section list/contract + unit test asserting 1:1 alignment.
  - *Failure mode 3: Rapid `Copy` clicks cause premature badge flicker* → Mitigated by monotonic `copy_feedback_seq` check inside async timer.
  - *Rollback*: Single-branch change isolated to `examples/gallery/`; reverting the commit restores the original `examples/gallery.rs` with zero library impact.
- **PR Slicing**: Single cohesive PR (`feat/gallery-component-showcase`) since all changes live under `examples/gallery/` with zero public library API changes.

---

## 6. Acceptance Criteria
- [ ] AC-1: `cargo run --example gallery` launches a `1280×820` 3-pane showcase (Top Bar, Left Sidebar with live `SearchInput` filter, Center Showcase, Right `"On This Page"` TOC rail) styled strictly with `OrbitTheme` tokens in both Noir Dark and Noir Light modes.
- [ ] AC-2: Sidebar lists `Overview`, `Foundations` (`Colors & Surfaces`, `Spacing & Radii`, `Typography`), and all 7 components (`Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, `Tooltip`); typing in the sidebar filter hides non-matching items and empty categories, and shows a clearable empty state when nothing matches.
- [ ] AC-3: Each Foundations and Component page renders Breadcrumb, Title/Description, `Examples` | `API` tabs (`orbit_ui::Tabs`), a Hero Preview card (`PREVIEW` badge + `<>` toggle + `Copy`), always-visible copyable `Usage` code blocks, multiple interactive variant/state example cards, and a structured `API` reference tab.
- [ ] AC-4: Clicking `<>` toggles that card's Rust snippet in place without resetting scroll; clicking `Copy` copies the exact snippet via GPUI clipboard and shows sequence-guarded `"Copied ✓"` feedback.
- [ ] AC-5: Clicking any Right TOC entry jumps `content_scroll` to the matching section; switching pages or `Examples` ↔ `API` tabs resets `content_scroll` to top without disturbing `sidebar_scroll`.
- [ ] AC-6: Global shortcuts `/` (focus sidebar search) and `T` (toggle theme) work when no text input is focused and NEVER fire while typing inside any `Input` or `SearchInput`.
- [ ] AC-7: `cargo test`, `cargo test --example gallery`, `cargo clippy --all-targets -- -D warnings`, and `verify_shift_left.py --changed` all pass with zero warnings and zero `unwrap`/`expect` violations.
