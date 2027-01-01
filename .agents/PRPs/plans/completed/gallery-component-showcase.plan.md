# Implementation Plan: Orbit UI Component Showcase Gallery

## Metadata
- **Feature**: Orbit UI Component Showcase Gallery (PrimeVue-Inspired 3-Pane Showcase)
- **Spec**: `.agents/PRPs/prds/gallery-component-showcase.prd.md`
- **Branch Name**: `feat/gallery-component-showcase`
- **Auto-Create PR**: `true`
- **Base Branch**: `main`
- **Estimated Scope**: `examples/gallery/` (replaces `examples/gallery.rs`; zero changes to `src/` or `Cargo.toml`)

---

## Approved Visual Prototype & Container-Reuse Invariants

### Scene 1 — Default 3-Pane Component Showcase (`Examples` Tab, `1280×820`)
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

### Scene 2 — `API` Tab Active, Scene 3 — Filtered Sidebar, Scene 4 — `Overview` & `Foundations`
- **`API` Tab**: Switches via `orbit_ui::Tabs` (`TabVariant::Underline`) to show `Props & Builders`, `Enums & Types`, and `Style Helpers` tables in the center pane and updates the Right TOC rail accordingly.
- **Sidebar Filter**: Live `orbit_ui::SearchInput` (`InputSize::Sm`, `.shortcut_hint("/")`) hides non-matching entries and empty category headers; zero matches show a clear empty-state message + `Clear` button.
- **`Overview` Page**: No `API` tab (`supports_api_tab == false`); displays clickable cards grouped by `Foundations (3)` and `Components (7)` that navigate directly to each page.

### Container-Reuse & Layout Stability Invariants
- Reuse `orbit_ui` components (`Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, `Tooltip`) and `OrbitTheme` styling helpers (`style_card`, `style_control`, `apply_text_step`, `OrbitTheme::get(cx)`).
- Independent `ScrollHandle`s for Left Sidebar (`sidebar_scroll`) and Center Content (`content_scroll`); Right TOC rail is static/scrollable independently if needed.
- Every TOC-anchored section MUST be a **direct child** of the `track_scroll(&self.content_scroll)` container at `TocItem::child_index`, so `content_scroll.scroll_to_top_of_item(ix)` jumps accurately regardless of whether any `<>` code block is expanded.
- Strictly zero `.unwrap()` or `.expect()` calls (package-level `[lints.clippy]` enforces `deny`).

---

## Contract-First Data Models & Lifecycle Invariants

### Module Layout (`examples/gallery/`)
```text
examples/gallery/
├── main.rs              # GalleryView entity, DemoStates, window boot, keyboard shortcuts, top-level 3-pane Render
├── catalog.rs           # PageId, CatalogGroup, PageTab, CatalogEntry, TocItem, ApiRow, ApiSection, filter_catalog(), page_toc()
├── chrome.rs            # Top bar, Left Sidebar (with SearchInput), Right "On This Page" TOC rail, Breadcrumb & Page Header
├── snippets.rs          # ShowcaseCard (PREVIEW + <> + Copy), CodeBlock (always-visible Copy), ApiTable renderer
└── pages/
    ├── mod.rs           # Page dispatcher + shared section builder ensuring 1:1 child_index <-> TocItem alignment
    ├── overview.rs      # Overview landing page with clickable Foundation & Component cards
    ├── foundations.rs   # Colors & Surfaces, Spacing & Radii, Typography pages (Examples + API)
    └── components.rs    # Button, Input, SearchInput, Badge, StatusDot, Tabs, Tooltip pages (Examples + API)
```
*(Delete the old single-file `examples/gallery.rs` when creating `examples/gallery/main.rs` so Cargo resolves `gallery` unambiguously.)*

### Concurrency & Lifecycle Invariants
1. **Input Focus Observation**: Observe `sidebar_search_state` and every interactive demo `Entity<InputState>` via `cx.observe(..., |_, _, cx| cx.notify()).detach()` so live filtering and live value previews update immediately on keystroke.
2. **Global Shortcut Focus Guard**: `GalleryView::is_any_input_focused(&self, window: &Window, cx: &App) -> bool` checks `input_focus_handle(state, cx).is_focused(window)` across `sidebar_search_state` and all demo `InputState` entities. Root `.on_key_down` ignores `/` and `t` whenever any input is focused (because `orbit_ui::Input` does not stop `KeyDownEvent` propagation). Pressing `Escape` while `sidebar_search_state` is focused clears the search (if non-empty) or blurs focus.
3. **Copy Feedback Sequence Guard**: `copy_snippet(snippet_id, code, cx)` writes `ClipboardItem::new_string(code.to_string())`, increments `self.copy_feedback_seq`, sets `self.copied_snippet = Some((snippet_id, seq))`, and spawns a `1500ms` timer via `cx.background_executor().timer(Duration::from_millis(1500))` that clears `copied_snippet` ONLY if `this.copied_snippet` still has `seq`.
4. **Navigation State Reset**: `select_page(page, cx)` sets `active_page = page`, `active_tab = PageTab::Examples`, clears `expanded_snippets` and `copied_snippet`, sets `active_toc_id` to the page's first TOC entry, and calls `self.content_scroll.set_offset(Point::default())`. `select_tab(tab, cx)` updates `active_tab`, resets `active_toc_id` to that tab's first TOC entry, and resets `self.content_scroll.set_offset(Point::default())`.

---

## Senior Design & Resilience Gate
- **Blast Radius**: Strictly contained to `examples/gallery/` (replaces `examples/gallery.rs`). Zero changes to `src/` or `Cargo.toml`.
- **Exemplars to Mirror**:
  - Component styling & builder patterns: [src/components/tabs.rs](file:///d:/Projects/orbit-ui/src/components/tabs.rs), [src/components/button.rs](file:///d:/Projects/orbit-ui/src/components/button.rs)
  - Existing token demos & gallery conventions: [examples/gallery.rs](file:///d:/Projects/orbit-ui/examples/gallery.rs)
  - Headless GPUI tests (`#[gpui::test]`, `debug_selector`, `debug_bounds`, `simulate_click`): [src/tests/button.rs](file:///d:/Projects/orbit-ui/src/tests/button.rs), [src/tests/tabs.rs](file:///d:/Projects/orbit-ui/src/tests/tabs.rs)
- **Failure Modes & Rollback**:
  - TOC index drift → prevented by shared section-list contract + unit test asserting `child_index` integrity for all 11 pages × 2 tabs.
  - Shortcut collisions with text inputs → prevented by `is_any_input_focused` guard + GPUI test typing `"t/"` into `SearchInput`.
  - Rollback: `git revert` restores original `examples/gallery.rs` with zero library impact.

---

## Step-by-Step Shift-Left Tasks

### Task 1: Define Catalog Metadata, Filtering, TOC, and API Reference Contracts (`examples/gallery/catalog.rs`)
- **ACTION**:
  - Replace `examples/gallery.rs` with `examples/gallery/main.rs` (minimal stub compiling cleanly) and create `examples/gallery/catalog.rs`.
  - Define `PageId` (11 variants), `CatalogGroup`, `PageTab`, `CatalogEntry`, `TocItem`, `ApiRow`, `ApiSection`.
  - Implement `CATALOG: &[CatalogEntry]`, `catalog_entry(PageId)`, `filter_catalog(query: &str) -> Vec<(CatalogGroup, Vec<&'static CatalogEntry>)>`, `page_toc(page: PageId, tab: PageTab) -> &'static [TocItem]`, and `page_api_sections(page: PageId) -> &'static [ApiSection]` covering accurate builder methods, enum variants, and `resolve_*` style helpers for all 3 Foundations and 7 Components (verified against `src/components/*.rs` and `src/theme/*.rs`).
- **TEST_FIRST**:
  - File: `examples/gallery/catalog.rs` (`#[cfg(test)] mod tests`)
  - Tests:
    1. `test_catalog_contains_all_eleven_pages_with_unique_ids`: verifies every `PageId` appears exactly once in `CATALOG` and matches its expected `CatalogGroup` and `supports_api_tab`.
    2. `test_filter_catalog_case_insensitive_and_omits_empty_groups`: fixtures `""` (returns 3 groups, 11 entries), `"tab"` (returns only `Components` with `Tabs`), `"tnum"` (matches `Typography` via keywords), `"zzzz-nonexistent"` (returns empty `Vec`).
    3. `test_page_toc_has_non_empty_monotonic_indices_for_all_pages_and_tabs`: asserts for every `PageId` and valid `PageTab`, `page_toc` is non-empty, starts at `child_index >= 1` (after child 0 header), has strictly increasing `child_index` values, and unique `id`s.
    4. `test_api_sections_present_for_all_non_overview_pages`: asserts every page with `supports_api_tab == true` returns non-empty `ApiSection`s with non-empty rows, and `Overview` returns empty.
- **IMPLEMENT**:
  - Implement `catalog.rs` with static tables matching exact public APIs in `src/components/` and `src/theme/`.
  - Keep `examples/gallery/main.rs` compiling with `mod catalog;` so `cargo test --example gallery` executes immediately.
- **MICRO_VALIDATE**:
  ```powershell
  cargo test --example gallery catalog::tests
  ```

### Task 2: Build Reusable Showcase Card, Code Block, and API Table Primitives (`examples/gallery/snippets.rs`)
- **ACTION**:
  - Create `examples/gallery/snippets.rs` implementing:
    - `render_code_block(snippet_id, code, copied_snippet, on_copy, theme)` — always-visible monospace code panel (`bg_panel`, `border.subtle`, `mono_font`, top/right `Copy` / `Copied ✓` ghost `Button`).
    - `render_showcase_card(snippet_id, code, is_expanded, is_copied, preview_content, on_toggle_code, on_copy, theme)` — PrimeVue-style preview card (`style_card`): centered/padded interactive preview body, bottom footer bar with `Badge::new("PREVIEW").tone(StatusTone::Neutral).variant(BadgeVariant::Outline)` on the left and `<>` toggle button + `Copy` (`Copied ✓`) button on the right, plus collapsible monospace Rust code drawer below when `is_expanded == true`.
    - `render_usage_section(import_id, import_code, basic_id, basic_code, ...)` — `Usage` heading + two `render_code_block` panels (import + minimal instantiation).
    - `render_api_section(section: &ApiSection, theme)` — section heading + crisp tabular `style_card` listing `Name`, `Signature / Type`, `Default`, and `Description` using `mono_font` for identifiers/types and `ui_font` for descriptions.
- **TEST_FIRST**:
  - File: `examples/gallery/snippets.rs` (`#[cfg(test)] mod tests`)
  - Tests:
    1. `test_showcase_card_toggles_code_drawer_and_invokes_copy`: `#[gpui::test]` rendering a `ShowcaseCard` in a minimal harness; asserts `debug_selector` for the code drawer is absent initially, appears after clicking `<>`, disappears on second click, and clicking `Copy` invokes the copy callback with the exact snippet string.
- **IMPLEMENT**:
  - Implement `snippets.rs` strictly using `OrbitTheme` tokens, `Button`, `Badge`, `Tooltip`, and `apply_text_step`. Add `debug_selector` hooks on `<>` toggle, `Copy` button, and code drawer for deterministic GPUI tests.
- **MICRO_VALIDATE**:
  ```powershell
  cargo test --example gallery snippets::tests
  ```

### Task 3: Implement 3-Pane Shell Chrome — Top Bar, Left Sidebar, Right TOC Rail (`examples/gallery/chrome.rs`)
- **ACTION**:
  - Create `examples/gallery/chrome.rs` implementing:
    - `render_top_bar(theme, on_toggle_theme)`: `48px` bar (`bg_panel`, `border_b_1`, `border.default`) with Orbit brand title + `Badge::new("v0.1.0")` on left, current polarity `Badge` (`Noir Dark` / `Noir Light`) + theme toggle `Button` (`.shortcut_hint("T")`) on right.
    - `render_sidebar(search_state, active_page, sidebar_scroll, on_select_page, on_clear_search, theme, cx)`: `236px` rail (`bg_sidebar`, `border_r_1`, `border.default`) with `SearchInput::new("gallery-sidebar-search", search_state).size(InputSize::Sm).shortcut_hint("/")` pinned at top, followed by independently scrolling filtered `CatalogGroup` sections (`OVERVIEW`, `FOUNDATIONS`, `COMPONENTS`), active item highlight (`accent.soft` background + `accent.accent` left indicator bar + `text.primary`), and empty-match state with `Button::new("clear-sidebar-filter", "Clear Filter")`.
    - `render_toc_rail(toc_items, active_toc_id, on_jump, theme)`: `196px` right rail (`border_l_1`, `border.subtle`) with `"ON THIS PAGE"` header and clickable section links (indented for nested examples, active link accented with `accent.accent` left border + `text.primary`).
    - `render_page_header(entry, active_tab, on_select_tab, theme)`: Breadcrumb (`COMPONENTS ▸ ACTIONS`), `size_xl` bold title, muted description, and (when `entry.supports_api_tab`) `Tabs::new("gallery-page-tabs").variant(TabVariant::Underline)` with `Examples` and `API` items.
- **TEST_FIRST**:
  - File: `examples/gallery/chrome.rs` (`#[cfg(test)] mod tests`)
  - Tests:
    1. `test_sidebar_filters_entries_and_shows_empty_state_with_clear`: `#[gpui::test]` verifying clicking a sidebar item updates `active_page`, setting `sidebar_search_state` to `"tooltip"` filters to only `Tooltip`, and setting it to `"nope"` renders the `clear-sidebar-filter` button which clears the filter on click.
- **IMPLEMENT**:
  - Implement `chrome.rs` with `debug_selector` hooks (`gallery-nav-<id>`, `gallery-toc-<id>`, `clear-sidebar-filter`, `gallery-theme-toggle`).
- **MICRO_VALIDATE**:
  ```powershell
  cargo test --example gallery chrome::tests
  ```

### Task 4: Implement `Overview` and `Foundations` Showcase Pages (`examples/gallery/pages/overview.rs`, `examples/gallery/pages/foundations.rs`)
- **ACTION**:
  - Create `examples/gallery/pages/mod.rs`, `examples/gallery/pages/overview.rs`, and `examples/gallery/pages/foundations.rs`.
  - **`Overview`**:
    - Direct children matching `page_toc(PageId::Overview, PageTab::Examples)`:
      - Child 0: Page Header (no `API` tab)
      - Child 1: `Foundations (3)` responsive flex-wrap grid of clickable cards (`Colors & Surfaces`, `Spacing & Radii`, `Typography`)
      - Child 2: `Components (7)` responsive flex-wrap grid of clickable cards (`Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, `Tooltip`) with live miniature preview accents.
  - **`Colors & Surfaces`** (`Examples` + `API`):
    - Hero Preview (60-30-10 surface + accent swatch strip), Usage (`OrbitTheme::get(cx)`), Examples: `Neutral Surfaces`, `Accent Tokens`, `Semantic Status Palette`.
    - `API` tab: `SurfaceTokens`, `BorderTokens`, `TextTokens`, `AccentTokens`, `SemanticTokens`, and `OrbitTheme` methods (`dark`, `light`, `toggle_polarity`, `style_card`, `style_control`, `style_overlay`).
  - **`Spacing & Radii`** (`Examples` + `API`):
    - Hero Preview (visual spacing scale bars), Usage, Examples: `4pt / 8pt Spacing Scale`, `Corner Radii`, `Border Widths`.
    - `API` tab: `SpacingTokens`, `RadiusTokens`, `BorderWidthTokens`.
  - **`Typography`** (`Examples` + `API`):
    - Hero Preview (scale steps + live `tnum` metrics), Usage (`apply_text_step`, `ui_font`, `tabular_ui_font`, `mono_font`), Examples: `Type Scale`, `Font Families & Weights`, `Tabular Numerals (tnum)`.
    - `API` tab: `TypographyTokens`, `TypographyScaleStep`, helper functions.
- **TEST_FIRST**:
  - File: `examples/gallery/pages/mod.rs` (`#[cfg(test)] mod tests`)
  - Tests:
    1. `test_overview_and_foundations_section_counts_match_toc`: asserts every `TocItem::child_index` for `Overview`, `Colors`, `Spacing`, and `Typography` (both `Examples` and `API` where supported) is strictly within the rendered direct children range.
- **IMPLEMENT**:
  - Build `overview.rs` and `foundations.rs` migrating and expanding all token previews from the original `examples/gallery.rs`, returning a `Vec<AnyElement>` of section blocks so the scroll container inserts them as direct children with guaranteed index alignment.
- **MICRO_VALIDATE**:
  ```powershell
  cargo test --example gallery pages::tests
  ```

### Task 5: Implement All 7 Individual Component Showcase Pages (`examples/gallery/pages/components.rs`)
- **ACTION**:
  - Create `examples/gallery/pages/components.rs` providing full PrimeVue-style `Examples` and `API` views for all 7 components (each returning direct-child section blocks matching `page_toc`):
    1. **`Button`**: Hero (all 4 variants + interactive click counter badge), Usage, Examples: `Basic`, `Variants` (Primary, Secondary, Ghost, Danger), `Sizes` (Sm, Md), `States` (Disabled, Loading + interactive `"Simulate Loading"` toggle), `Shortcuts & Tooltips`.
    2. **`Input`**: Hero (interactive input with live value echo), Usage (`create_input_state` + `Input::new`), Examples: `Basic`, `Sizes` (Sm, Md), `Prefix & Clearable`, `Shortcut Hint`, `Disabled`.
    3. **`SearchInput`**: Hero (live search bar with `/` shortcut + live query preview), Usage, Examples: `Basic`, `Sizes` (Sm, Md), `Shortcut Hint & Clear Callback` (shows clear count), `Disabled`.
    4. **`Badge`**: Hero (semantic badge strip), Usage, Examples: `Variants` (Soft, Outline, Inline), `Semantic Tones` (Neutral, Success, Warning, Danger, Info), `With Status Dot`, `Tabular Numerals` (aligned KPI counters).
    5. **`StatusDot`**: Hero (live status row with pulse rings), Usage, Examples: `Semantic Tones`, `Sizes` (6px, 8px, 10px, 12px), `Pulse Ring`.
    6. **`Tabs`**: Hero (interactive Underline tabs with live panel body), Usage, Examples: `Underline Variant` (with badge, tooltip, disabled tab), `Segmented Variant` (filter counts + live selection readout), `Badges & Disabled Items`.
    7. **`Tooltip`**: Hero (hover targets showcasing plain, shortcut, and monospace truncated tooltips), Usage (`tooltip_view(Tooltip::new(...))`), Examples: `Basic`, `With Shortcut`, `Truncated & Monospace` (`Tooltip::truncated(...).monospace(true)`), `Custom Max Width`.
  - Each page's `API` tab renders `page_api_sections(page)` via `snippets::render_api_section`.
- **TEST_FIRST**:
  - File: `examples/gallery/pages/mod.rs` (`#[cfg(test)] mod tests`)
  - Tests:
    1. `test_all_component_pages_section_counts_match_toc`: verifies every component `PageId` (`Button`, `Input`, `SearchInput`, `Badge`, `StatusDot`, `Tabs`, `Tooltip`) renders direct child sections matching `page_toc(page, PageTab::Examples)` and `page_toc(page, PageTab::Api)` with zero index drift.
- **IMPLEMENT**:
  - Implement all 7 component showcase builders backed by dedicated `DemoStates` fields owned by `GalleryView` (persisted across re-renders so typing/clicking inside previews preserves state smoothly).
- **MICRO_VALIDATE**:
  ```powershell
  cargo test --example gallery pages::tests
  ```

### Task 6: Wire Complete `GalleryView`, Shortcuts, Scroll Jumps, Clipboard Feedback, and End-to-End GPUI Tests (`examples/gallery/main.rs`)
- **ACTION**:
  - Complete `examples/gallery/main.rs` uniting `catalog`, `chrome`, `snippets`, and `pages`:
    - `GalleryView` state: `active_page`, `active_tab`, `active_toc_id`, `sidebar_search_state`, `sidebar_scroll`, `content_scroll`, `expanded_snippets`, `copied_snippet`, `copy_feedback_seq`, and `DemoStates` (all `Entity<InputState>` instances observed via `cx.observe`).
    - Root window `1280×820` centered, `OrbitTheme` initialized via `orbit_ui::init(cx)`.
    - Global `.on_key_down` implementing `/` (focus sidebar search), `t` (toggle polarity), and `Escape` (clear/blur sidebar search), guarded by `!self.is_any_input_focused(window, cx)`.
    - `copy_snippet` writing `ClipboardItem::new_string` with sequence-guarded 1.5s timer reset.
    - Clean `select_page`, `select_tab`, `toggle_snippet`, `jump_to_toc` methods.
- **TEST_FIRST**:
  - File: `examples/gallery/main.rs` (`#[cfg(test)] mod tests`)
  - Tests:
    1. `test_gallery_navigation_switches_pages_and_tabs_and_resets_scroll`: `#[gpui::test]` instantiating `GalleryView`, clicking `Button` in sidebar -> verifies `active_page == PageId::Button`, clicking `API` tab -> verifies `active_tab == PageTab::Api`, clicking `Overview` -> verifies `active_page == PageId::Overview` and `active_tab == PageTab::Examples`.
    2. `test_gallery_code_toggle_and_copy_feedback_sequence_guard`: `#[gpui::test]` clicking `<>` expands code block without resetting `active_page`, clicking `Copy` updates `copied_snippet` and writes snippet to test clipboard, and a second rapid copy increments `copy_feedback_seq` so the older sequence cannot clear the newer badge.
    3. `test_gallery_global_shortcuts_respect_input_focus_guard`: `#[gpui::test]` verifying pressing `t` when unfocused toggles `OrbitTheme::is_dark`, while focusing `sidebar_search_state` and typing `"tabs"` inserts `"tabs"` into `sidebar_search_state` WITHOUT toggling `OrbitTheme::is_dark`.
    4. `test_gallery_renders_all_pages_and_tabs_in_dark_and_light_without_panic`: `#[gpui::test]` cycling through all 11 `PageId`s × valid `PageTab`s in both Noir Dark and Noir Light modes and asserting clean render + non-zero bounds.
- **IMPLEMENT**:
  - Wire full `GalleryView::render` and helper methods in `examples/gallery/main.rs`.
- **MICRO_VALIDATE**:
  ```powershell
  cargo test --example gallery
  ```

---

## Final Validation & Verification Gates

Run all gates before reporting completion or creating the PR:

1. **Level 0 — Shift-Left Pre-Flight Scanner**:
   ```powershell
   python -c "import os, subprocess, sys; p = '.agents/scripts/verify_shift_left.py'; p = p if os.path.exists(p) else os.path.expanduser('~/.gemini/config/plugins/my-harness/scripts/verify_shift_left.py'); sys.exit(subprocess.call([sys.executable, p, '--changed']) if os.path.exists(p) else 0)"
   ```
2. **Library & Crate Isolation Tests**:
   ```powershell
   cargo test
   ```
3. **Gallery Showcase Unit & Headless GPUI Tests**:
   ```powershell
   cargo test --example gallery
   ```
4. **Strict Lint & Format Checks (enforces `unwrap_used = deny`, `expect_used = deny`)**:
   ```powershell
   cargo clippy --all-targets -- -D warnings; cargo fmt --check
   ```
5. **Binary Smoke Build**:
   ```powershell
   cargo build --example gallery
   ```
