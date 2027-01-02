#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    Overview,
    Colors,
    Spacing,
    Typography,
    Glass,
    Motion,
    Overlays,
    Button,
    Input,
    SearchInput,
    Badge,
    StatusDot,
    Tabs,
    Tooltip,
    SegmentedControl,
    SettingRow,
    Slider,
    Switch,
    Checkbox,
    Alert,
    Spinner,
    Progress,
    EmptyState,
    CopyButton,
    DescriptionList,
}

impl PageId {
    pub const ALL: &[Self] = &[
        Self::Overview,
        Self::Colors,
        Self::Spacing,
        Self::Typography,
        Self::Glass,
        Self::Motion,
        Self::Overlays,
        Self::Button,
        Self::Input,
        Self::SearchInput,
        Self::Badge,
        Self::StatusDot,
        Self::Tabs,
        Self::Tooltip,
        Self::SegmentedControl,
        Self::SettingRow,
        Self::Slider,
        Self::Switch,
        Self::Checkbox,
        Self::Alert,
        Self::Spinner,
        Self::Progress,
        Self::EmptyState,
        Self::CopyButton,
        Self::DescriptionList,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Colors => "colors",
            Self::Spacing => "spacing",
            Self::Typography => "typography",
            Self::Glass => "glass",
            Self::Motion => "motion",
            Self::Overlays => "overlays",
            Self::Button => "button",
            Self::Input => "input",
            Self::SearchInput => "search-input",
            Self::Badge => "badge",
            Self::StatusDot => "status-dot",
            Self::Tabs => "tabs",
            Self::Tooltip => "tooltip",
            Self::SegmentedControl => "segmented-control",
            Self::SettingRow => "setting-row",
            Self::Slider => "slider",
            Self::Switch => "switch",
            Self::Checkbox => "checkbox",
            Self::Alert => "alert",
            Self::Spinner => "spinner",
            Self::Progress => "progress",
            Self::EmptyState => "empty-state",
            Self::CopyButton => "copy-button",
            Self::DescriptionList => "description-list",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CatalogGroup {
    Overview,
    Foundations,
    Components,
}

impl CatalogGroup {
    pub const ALL: &[Self] = &[Self::Overview, Self::Foundations, Self::Components];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW",
            Self::Foundations => "FOUNDATIONS",
            Self::Components => "COMPONENTS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PageTab {
    #[default]
    Examples,
    Api,
}

impl PageTab {
    pub const fn id_str(self) -> &'static str {
        match self {
            Self::Examples => "examples",
            Self::Api => "api",
        }
    }

    pub fn from_id_str(id: &str) -> Self {
        match id {
            "api" => Self::Api,
            _ => Self::Examples,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CatalogEntry {
    pub id: PageId,
    pub group: CatalogGroup,
    pub category_label: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub keywords: &'static [&'static str],
    pub supports_api_tab: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TocItem {
    pub id: &'static str,
    pub label: &'static str,
    /// Direct child index inside the scroll container (0 is always the page header).
    pub child_index: usize,
    pub indent: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct ApiRow {
    pub name: &'static str,
    pub signature: &'static str,
    pub default_value: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ApiSection {
    pub id: &'static str,
    pub title: &'static str,
    pub rows: &'static [ApiRow],
}

pub const CATALOG: &[CatalogEntry] = &[
    CatalogEntry {
        id: PageId::Overview,
        group: CatalogGroup::Overview,
        category_label: "DOCUMENTATION",
        title: "Orbit UI Overview",
        description: "Standalone GPUI frosted-glass component library, configurable optics engine, and interruptible spring physics.",
        keywords: &[
            "overview",
            "home",
            "index",
            "orbit",
            "gallery",
            "components",
        ],
        supports_api_tab: false,
    },
    CatalogEntry {
        id: PageId::Colors,
        group: CatalogGroup::Foundations,
        category_label: "DESIGN TOKENS",
        title: "Colors & Surfaces",
        description: "60-30-10 Noir surface hierarchy, hairline borders, text contrast roles, accent states, and semantic status palettes.",
        keywords: &[
            "color", "colors", "surface", "surfaces", "noir", "accent", "semantic", "palette",
            "border", "dark", "light",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Spacing,
        group: CatalogGroup::Foundations,
        category_label: "DESIGN TOKENS",
        title: "Spacing & Radii",
        description: "4pt / 8pt layout rhythm, control and card corner radii, and 1px hairline / 2px focus ring border widths.",
        keywords: &[
            "spacing", "radii", "radius", "border", "hairline", "scale", "4pt", "8pt", "padding",
            "gap",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Typography,
        group: CatalogGroup::Foundations,
        category_label: "DESIGN TOKENS",
        title: "Typography",
        description: "Inter Variable UI scale, Geist Mono technical styling, and OpenType tabular numerals (tnum) for aligned telemetry.",
        keywords: &[
            "typography",
            "font",
            "fonts",
            "text",
            "scale",
            "mono",
            "inter",
            "tnum",
            "tabular",
            "numerals",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Glass,
        group: CatalogGroup::Foundations,
        category_label: "OPTICS ENGINE",
        title: "Glass & Surfaces",
        description: "Configurable frosted glass tiers (Subtle, Floating, Elevated, Pill), outer-only halo shadows, and native wallpaper/acrylic backdrops.",
        keywords: &[
            "glass", "frosted", "blur", "wallpaper", "acrylic", "shadow", "tint", "border",
            "surface", "elevation",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Motion,
        group: CatalogGroup::Foundations,
        category_label: "PHYSICS",
        title: "Motion & Springs",
        description: "240Hz substepped interruptible 1D damped springs preserving momentum mid-flight with configurable character and speed.",
        keywords: &[
            "motion", "spring", "physics", "animation", "velocity", "impulse", "clock", "smooth",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Overlays,
        group: CatalogGroup::Components,
        category_label: "OVERLAYS & SETTINGS",
        title: "Overlays & Settings",
        description: "High-legibility frosted Dialog, AlertDialog, Popover, Select, Menu, and closable modal SettingsLayout headers.",
        keywords: &[
            "overlay", "overlays", "dialog", "modal", "alertdialog", "popover", "select", "menu",
            "settings", "scrim", "frosted",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Button,
        group: CatalogGroup::Components,
        category_label: "ACTIONS",
        title: "Button",
        description: "Interactive action control styled with Orbit Noir tokens, variants, sizes, loading, disabled, and shortcut hints.",
        keywords: &[
            "button",
            "action",
            "click",
            "primary",
            "secondary",
            "ghost",
            "danger",
            "loading",
            "shortcut",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Input,
        group: CatalogGroup::Components,
        category_label: "FORMS",
        title: "Input",
        description: "Orbit-themed single-line text input backed directly by GPUI FocusHandle and InputState entity.",
        keywords: &[
            "input",
            "text",
            "field",
            "form",
            "clearable",
            "prefix",
            "focus",
            "placeholder",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::SearchInput,
        group: CatalogGroup::Components,
        category_label: "FORMS",
        title: "SearchInput",
        description: "Search-oriented wrapper around Input with a leading Search prefix, clearable default, and shortcut hint support.",
        keywords: &[
            "search",
            "searchinput",
            "filter",
            "query",
            "clear",
            "shortcut",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Badge,
        group: CatalogGroup::Components,
        category_label: "DATA DISPLAY",
        title: "Badge",
        description: "Compact semantic status or numeric count badge supporting Soft, Outline, and Inline variants with optional dots and tnum.",
        keywords: &[
            "badge", "tag", "pill", "status", "count", "soft", "outline", "inline", "tabular",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::StatusDot,
        group: CatalogGroup::Components,
        category_label: "DATA DISPLAY",
        title: "StatusDot",
        description: "Compact circular semantic status indicator dot with configurable diameter and translucent pulse halo ring.",
        keywords: &[
            "statusdot",
            "dot",
            "indicator",
            "pulse",
            "ring",
            "health",
            "status",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Tabs,
        group: CatalogGroup::Components,
        category_label: "NAVIGATION",
        title: "Tabs",
        description: "Horizontal tab strip supporting Underline and Segmented variants, trailing count badges, tooltips, and disabled items.",
        keywords: &[
            "tabs",
            "tab",
            "navigation",
            "underline",
            "segmented",
            "switch",
            "panel",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Tooltip,
        group: CatalogGroup::Components,
        category_label: "OVERLAYS",
        title: "Tooltip",
        description: "Overlay tooltip supporting wrapped long strings, monospace text with tnum, custom max widths, and keyboard shortcut hints.",
        keywords: &[
            "tooltip",
            "hover",
            "overlay",
            "truncated",
            "monospace",
            "shortcut",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::SegmentedControl,
        group: CatalogGroup::Components,
        category_label: "NAVIGATION",
        title: "SegmentedControl",
        description: "Pill segmented bar supporting compact auto-width items or a fixed-width spring-gliding active capsule.",
        keywords: &[
            "segmented", "segment", "pill", "toggle", "selector", "navigation", "spring",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::SettingRow,
        group: CatalogGroup::Components,
        category_label: "LAYOUT",
        title: "SettingRow",
        description: "Two-column preferences row pairing title and optional muted subtitle with a right-aligned interactive control.",
        keywords: &[
            "setting", "settings", "row", "preferences", "form", "layout", "config",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Slider,
        group: CatalogGroup::Components,
        category_label: "FORMS",
        title: "Slider",
        description: "Interactive horizontal slider supporting circular Knob and filled Capsule variants with click and drag scrubbing.",
        keywords: &[
            "slider", "range", "scrub", "drag", "knob", "capsule", "value",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Switch,
        group: CatalogGroup::Components,
        category_label: "FORMS",
        title: "Switch",
        description: "Pill boolean toggle with optional spring-driven travel progress and accent fill.",
        keywords: &[
            "switch", "toggle", "boolean", "checkbox", "pill", "on", "off",
        ],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Checkbox,
        group: CatalogGroup::Components,
        category_label: "FORMS",
        title: "Checkbox",
        description: "Tri-state interactive checkbox supporting checked, indeterminate, disabled, and label variants.",
        keywords: &["checkbox", "check", "indeterminate", "selection", "form"],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Alert,
        group: CatalogGroup::Components,
        category_label: "FEEDBACK",
        title: "Alert",
        description: "Semantic frosted alert card and workspace banner with info, success, warning, and danger tones.",
        keywords: &["alert", "banner", "warning", "error", "danger", "notice"],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Spinner,
        group: CatalogGroup::Components,
        category_label: "FEEDBACK",
        title: "Spinner",
        description: "Pure-GPUI vector circular loading spinner synchronized via GPUI animations.",
        keywords: &["spinner", "loading", "busy", "indicator", "arc"],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::Progress,
        group: CatalogGroup::Components,
        category_label: "FEEDBACK",
        title: "Progress",
        description: "Determinate and indeterminate horizontal ProgressBar and circular vector ProgressRing.",
        keywords: &["progress", "bar", "ring", "telemetry", "percent", "meter"],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::EmptyState,
        group: CatalogGroup::Components,
        category_label: "DATA DISPLAY",
        title: "EmptyState",
        description: "Centered frosted glass empty placeholder with icon badge, description, and action slot.",
        keywords: &["empty", "placeholder", "zero", "fallback", "state"],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::CopyButton,
        group: CatalogGroup::Components,
        category_label: "ACTIONS",
        title: "CopyButton",
        description: "Clipboard button supporting static payloads, lazy resolvers, tooltips, and on_copied hooks.",
        keywords: &["copy", "clipboard", "button", "paste", "snippet"],
        supports_api_tab: true,
    },
    CatalogEntry {
        id: PageId::DescriptionList,
        group: CatalogGroup::Components,
        category_label: "DATA DISPLAY",
        title: "DescriptionList",
        description: "Bordered glass key-value metadata table with monospace values and arbitrary element cells.",
        keywords: &["description", "metadata", "key-value", "kv", "details", "list"],
        supports_api_tab: true,
    },
];

pub fn catalog_entry(id: PageId) -> &'static CatalogEntry {
    match CATALOG.iter().find(|entry| entry.id == id) {
        Some(entry) => entry,
        None => &CATALOG[0],
    }
}

pub fn filter_catalog(query: &str) -> Vec<(CatalogGroup, Vec<&'static CatalogEntry>)> {
    let needle = query.trim().to_ascii_lowercase();
    let mut grouped = Vec::new();

    for &group in CatalogGroup::ALL {
        let entries: Vec<&'static CatalogEntry> = CATALOG
            .iter()
            .filter(|entry| entry.group == group)
            .filter(|entry| {
                if needle.is_empty() {
                    return true;
                }
                entry.title.to_ascii_lowercase().contains(&needle)
                    || entry.description.to_ascii_lowercase().contains(&needle)
                    || entry.category_label.to_ascii_lowercase().contains(&needle)
                    || entry.keywords.iter().any(|kw| kw.contains(&needle))
            })
            .collect();
        if !entries.is_empty() {
            grouped.push((group, entries));
        }
    }

    grouped
}

const TOC_OVERVIEW: &[TocItem] = &[
    TocItem {
        id: "foundations",
        label: "Foundations",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "components",
        label: "Components",
        child_index: 2,
        indent: false,
    },
];

const TOC_COLORS_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "surfaces",
        label: "Neutral Surfaces",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "accents",
        label: "Accent Tokens",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "semantics",
        label: "Semantic Palette",
        child_index: 5,
        indent: true,
    },
];

const TOC_COLORS_API: &[TocItem] = &[
    TocItem {
        id: "surface-tokens",
        label: "SurfaceTokens",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "border-tokens",
        label: "BorderTokens",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "text-tokens",
        label: "TextTokens",
        child_index: 3,
        indent: false,
    },
    TocItem {
        id: "accent-tokens",
        label: "AccentTokens",
        child_index: 4,
        indent: false,
    },
    TocItem {
        id: "semantic-tokens",
        label: "SemanticTokens",
        child_index: 5,
        indent: false,
    },
    TocItem {
        id: "orbit-theme-methods",
        label: "OrbitTheme Methods",
        child_index: 6,
        indent: false,
    },
];

const TOC_SPACING_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "spacing-scale",
        label: "4pt / 8pt Scale",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "corner-radii",
        label: "Corner Radii",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "border-widths",
        label: "Border Widths",
        child_index: 5,
        indent: true,
    },
];

const TOC_SPACING_API: &[TocItem] = &[
    TocItem {
        id: "spacing-tokens",
        label: "SpacingTokens",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "radius-tokens",
        label: "RadiusTokens",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "border-width-tokens",
        label: "BorderWidthTokens",
        child_index: 3,
        indent: false,
    },
];

const TOC_TYPOGRAPHY_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "type-scale",
        label: "Type Scale",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "font-families",
        label: "Font Families",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "tabular-numerals",
        label: "Tabular Numerals",
        child_index: 5,
        indent: true,
    },
];

const TOC_TYPOGRAPHY_API: &[TocItem] = &[
    TocItem {
        id: "typography-tokens",
        label: "TypographyTokens",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "typography-helpers",
        label: "Helpers & Methods",
        child_index: 2,
        indent: false,
    },
];

const TOC_BUTTON_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "basic",
        label: "Basic",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "variants",
        label: "Variants",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "sizes",
        label: "Sizes",
        child_index: 5,
        indent: true,
    },
    TocItem {
        id: "states",
        label: "States",
        child_index: 6,
        indent: true,
    },
    TocItem {
        id: "shortcuts",
        label: "Shortcuts & Tooltips",
        child_index: 7,
        indent: true,
    },
];

const TOC_BUTTON_API: &[TocItem] = &[
    TocItem {
        id: "button-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "button-types",
        label: "Enums & Types",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "button-helpers",
        label: "Style Helpers",
        child_index: 3,
        indent: false,
    },
];

const TOC_INPUT_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "basic",
        label: "Basic",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "sizes",
        label: "Sizes",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "prefix-clearable",
        label: "Prefix & Clearable",
        child_index: 5,
        indent: true,
    },
    TocItem {
        id: "shortcut-hint",
        label: "Shortcut Hint",
        child_index: 6,
        indent: true,
    },
    TocItem {
        id: "disabled",
        label: "Disabled",
        child_index: 7,
        indent: true,
    },
];

const TOC_INPUT_API: &[TocItem] = &[
    TocItem {
        id: "input-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "input-types",
        label: "Enums & Types",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "input-helpers",
        label: "State & Style Helpers",
        child_index: 3,
        indent: false,
    },
];

const TOC_SEARCH_INPUT_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "basic",
        label: "Basic",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "sizes",
        label: "Sizes",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "clear-callback",
        label: "Shortcut & Clear",
        child_index: 5,
        indent: true,
    },
    TocItem {
        id: "disabled",
        label: "Disabled",
        child_index: 6,
        indent: true,
    },
];

const TOC_SEARCH_INPUT_API: &[TocItem] = &[
    TocItem {
        id: "search-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "search-helpers",
        label: "State Helpers",
        child_index: 2,
        indent: false,
    },
];

const TOC_BADGE_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "variants",
        label: "Variants",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "tones",
        label: "Semantic Tones",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "with-dot",
        label: "With Status Dot",
        child_index: 5,
        indent: true,
    },
    TocItem {
        id: "tabular",
        label: "Tabular Numerals",
        child_index: 6,
        indent: true,
    },
];

const TOC_BADGE_API: &[TocItem] = &[
    TocItem {
        id: "badge-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "badge-types",
        label: "Enums & Types",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "badge-helpers",
        label: "Style Helpers",
        child_index: 3,
        indent: false,
    },
];

const TOC_STATUS_DOT_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "tones",
        label: "Semantic Tones",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "sizes",
        label: "Sizes",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "pulse-ring",
        label: "Pulse Ring",
        child_index: 5,
        indent: true,
    },
];

const TOC_STATUS_DOT_API: &[TocItem] = &[
    TocItem {
        id: "status-dot-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "status-dot-helpers",
        label: "Style Helpers",
        child_index: 2,
        indent: false,
    },
];

const TOC_TABS_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "underline",
        label: "Underline Variant",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "segmented",
        label: "Segmented Variant",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "badges-disabled",
        label: "Badges & Disabled",
        child_index: 5,
        indent: true,
    },
];

const TOC_TABS_API: &[TocItem] = &[
    TocItem {
        id: "tabs-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "tabs-item-builders",
        label: "TabItem Builders",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "tabs-types",
        label: "Enums & Style Helpers",
        child_index: 3,
        indent: false,
    },
];

const TOC_TOOLTIP_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "basic",
        label: "Basic",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "shortcut",
        label: "With Shortcut",
        child_index: 4,
        indent: true,
    },
    TocItem {
        id: "truncated",
        label: "Truncated & Mono",
        child_index: 5,
        indent: true,
    },
    TocItem {
        id: "max-width",
        label: "Custom Max Width",
        child_index: 6,
        indent: true,
    },
];

const TOC_TOOLTIP_API: &[TocItem] = &[
    TocItem {
        id: "tooltip-builders",
        label: "Props & Builders",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "tooltip-helpers",
        label: "Helper Functions",
        child_index: 2,
        indent: false,
    },
];

const TOC_GLASS_EXAMPLES: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
    TocItem { id: "tiers", label: "Elevation Tiers", child_index: 3, indent: true },
    TocItem { id: "lift-tint", label: "Lift & Accent Tint", child_index: 4, indent: true },
];

const TOC_GLASS_API: &[TocItem] = &[
    TocItem { id: "glass-builders", label: "GlassSurface Builders", child_index: 1, indent: false },
    TocItem { id: "glass-config", label: "GlassConfig & Backdrop", child_index: 2, indent: false },
];

const TOC_MOTION_EXAMPLES: &[TocItem] = &[
    TocItem { id: "preview", label: "Interactive Spring Lab", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
    TocItem { id: "presets", label: "Spring Presets", child_index: 3, indent: true },
    TocItem { id: "hover-highlight", label: "Gliding Hover Highlight", child_index: 4, indent: true },
];

const TOC_MOTION_API: &[TocItem] = &[
    TocItem { id: "motion-types", label: "SpringValue & Clock", child_index: 1, indent: false },
    TocItem { id: "hover-highlight-api", label: "HoverHighlight & Group", child_index: 2, indent: false },
];

const TOC_SEGMENTED_EXAMPLES: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
    TocItem { id: "compact", label: "Auto-Width Compact", child_index: 3, indent: true },
];

const TOC_SEGMENTED_API: &[TocItem] = &[
    TocItem { id: "segmented-builders", label: "Props & Builders", child_index: 1, indent: false },
];

const TOC_SETTING_ROW_EXAMPLES: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
];

const TOC_SETTING_ROW_API: &[TocItem] = &[
    TocItem { id: "setting-row-builders", label: "Props & Builders", child_index: 1, indent: false },
];

const TOC_SLIDER_EXAMPLES: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
    TocItem { id: "variants", label: "Knob & Capsule", child_index: 3, indent: true },
];

const TOC_SLIDER_API: &[TocItem] = &[
    TocItem { id: "slider-builders", label: "Props & Builders", child_index: 1, indent: false },
];

const TOC_SWITCH_EXAMPLES: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
    TocItem { id: "states", label: "States", child_index: 3, indent: true },
];

const TOC_SWITCH_API: &[TocItem] = &[
    TocItem { id: "switch-builders", label: "Props & Builders", child_index: 1, indent: false },
];

const TOC_PRIMITIVE_3: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
    TocItem { id: "details", label: "Variants", child_index: 3, indent: true },
];

const TOC_PRIMITIVE_2: &[TocItem] = &[
    TocItem { id: "preview", label: "Overview Preview", child_index: 1, indent: false },
    TocItem { id: "usage", label: "Usage", child_index: 2, indent: false },
];

const TOC_PRIMITIVE_API: &[TocItem] = &[
    TocItem { id: "primitive-builders", label: "Props & Builders", child_index: 1, indent: false },
];

const TOC_OVERLAYS_EXAMPLES: &[TocItem] = &[
    TocItem {
        id: "preview",
        label: "Overview Preview",
        child_index: 1,
        indent: false,
    },
    TocItem {
        id: "usage",
        label: "Usage",
        child_index: 2,
        indent: false,
    },
    TocItem {
        id: "floating-overlays",
        label: "Floating Overlays",
        child_index: 3,
        indent: true,
    },
    TocItem {
        id: "settings-modal",
        label: "Settings Modal",
        child_index: 4,
        indent: true,
    },
];

const TOC_OVERLAYS_API: &[TocItem] = &[TocItem {
    id: "overlays-builders",
    label: "Overlay & Settings API",
    child_index: 1,
    indent: false,
}];

pub fn page_toc(page: PageId, tab: PageTab) -> &'static [TocItem] {
    match (page, tab) {
        (PageId::Overview, _) => TOC_OVERVIEW,
        (PageId::Colors, PageTab::Examples) => TOC_COLORS_EXAMPLES,
        (PageId::Colors, PageTab::Api) => TOC_COLORS_API,
        (PageId::Spacing, PageTab::Examples) => TOC_SPACING_EXAMPLES,
        (PageId::Spacing, PageTab::Api) => TOC_SPACING_API,
        (PageId::Typography, PageTab::Examples) => TOC_TYPOGRAPHY_EXAMPLES,
        (PageId::Typography, PageTab::Api) => TOC_TYPOGRAPHY_API,
        (PageId::Glass, PageTab::Examples) => TOC_GLASS_EXAMPLES,
        (PageId::Glass, PageTab::Api) => TOC_GLASS_API,
        (PageId::Motion, PageTab::Examples) => TOC_MOTION_EXAMPLES,
        (PageId::Motion, PageTab::Api) => TOC_MOTION_API,
        (PageId::Overlays, PageTab::Examples) => TOC_OVERLAYS_EXAMPLES,
        (PageId::Overlays, PageTab::Api) => TOC_OVERLAYS_API,
        (PageId::Button, PageTab::Examples) => TOC_BUTTON_EXAMPLES,
        (PageId::Button, PageTab::Api) => TOC_BUTTON_API,
        (PageId::Input, PageTab::Examples) => TOC_INPUT_EXAMPLES,
        (PageId::Input, PageTab::Api) => TOC_INPUT_API,
        (PageId::SearchInput, PageTab::Examples) => TOC_SEARCH_INPUT_EXAMPLES,
        (PageId::SearchInput, PageTab::Api) => TOC_SEARCH_INPUT_API,
        (PageId::Badge, PageTab::Examples) => TOC_BADGE_EXAMPLES,
        (PageId::Badge, PageTab::Api) => TOC_BADGE_API,
        (PageId::StatusDot, PageTab::Examples) => TOC_STATUS_DOT_EXAMPLES,
        (PageId::StatusDot, PageTab::Api) => TOC_STATUS_DOT_API,
        (PageId::Tabs, PageTab::Examples) => TOC_TABS_EXAMPLES,
        (PageId::Tabs, PageTab::Api) => TOC_TABS_API,
        (PageId::Tooltip, PageTab::Examples) => TOC_TOOLTIP_EXAMPLES,
        (PageId::Tooltip, PageTab::Api) => TOC_TOOLTIP_API,
        (PageId::SegmentedControl, PageTab::Examples) => TOC_SEGMENTED_EXAMPLES,
        (PageId::SegmentedControl, PageTab::Api) => TOC_SEGMENTED_API,
        (PageId::SettingRow, PageTab::Examples) => TOC_SETTING_ROW_EXAMPLES,
        (PageId::SettingRow, PageTab::Api) => TOC_SETTING_ROW_API,
        (PageId::Slider, PageTab::Examples) => TOC_SLIDER_EXAMPLES,
        (PageId::Slider, PageTab::Api) => TOC_SLIDER_API,
        (PageId::Switch, PageTab::Examples) => TOC_SWITCH_EXAMPLES,
        (PageId::Switch, PageTab::Api) => TOC_SWITCH_API,
        (PageId::Checkbox | PageId::Alert, PageTab::Examples) => TOC_PRIMITIVE_3,
        (
            PageId::Spinner | PageId::Progress | PageId::EmptyState | PageId::CopyButton | PageId::DescriptionList,
            PageTab::Examples,
        ) => TOC_PRIMITIVE_2,
        (
            PageId::Checkbox
            | PageId::Alert
            | PageId::Spinner
            | PageId::Progress
            | PageId::EmptyState
            | PageId::CopyButton
            | PageId::DescriptionList,
            PageTab::Api,
        ) => TOC_PRIMITIVE_API,
    }
}

const API_COLORS: &[ApiSection] = &[
    ApiSection {
        id: "surface-tokens",
        title: "SurfaceTokens",
        rows: &[
            ApiRow {
                name: "bg_app",
                signature: "Rgba",
                default_value: "#0b0d0f / #ffffff",
                description: "Base application canvas (60% surface budget).",
            },
            ApiRow {
                name: "bg_panel",
                signature: "Rgba",
                default_value: "#111419 / #f8f9fa",
                description: "Docked panels, top bars, and code blocks.",
            },
            ApiRow {
                name: "bg_sidebar",
                signature: "Rgba",
                default_value: "#0f1216 / #f3f4f6",
                description: "Navigation rail and secondary chrome.",
            },
            ApiRow {
                name: "bg_card",
                signature: "Rgba",
                default_value: "#13171d / #ffffff",
                description: "Primary card containers and preview frames.",
            },
            ApiRow {
                name: "bg_elevated",
                signature: "Rgba",
                default_value: "#1a1d21 / #ffffff",
                description: "Secondary controls and raised surfaces.",
            },
            ApiRow {
                name: "bg_hover",
                signature: "Rgba",
                default_value: "#1e2228 / #e9ecef",
                description: "Pointer hover background feedback.",
            },
            ApiRow {
                name: "bg_active",
                signature: "Rgba",
                default_value: "#15181c / #e2e6ec",
                description: "Pressed or active surface feedback.",
            },
            ApiRow {
                name: "bg_input",
                signature: "Rgba",
                default_value: "#1a1d21 / #ffffff",
                description: "Text input background surface.",
            },
            ApiRow {
                name: "bg_overlay",
                signature: "Rgba",
                default_value: "#0e1012 / #ffffff",
                description: "Tooltips, popovers, and floating menus.",
            },
            ApiRow {
                name: "bg_mask",
                signature: "Rgba",
                default_value: "rgba(0,0,0,0.6/0.4)",
                description: "Modal backdrop scrim overlay.",
            },
        ],
    },
    ApiSection {
        id: "border-tokens",
        title: "BorderTokens",
        rows: &[
            ApiRow {
                name: "default",
                signature: "Rgba",
                default_value: "#1f2226 / #e2e5ea",
                description: "Standard hairline divider and control border.",
            },
            ApiRow {
                name: "strong",
                signature: "Rgba",
                default_value: "#2a2d31 / #cfd5de",
                description: "High-contrast overlay and swatch border.",
            },
            ApiRow {
                name: "subtle",
                signature: "Rgba",
                default_value: "#16181b / #eceef2",
                description: "Quiet structural separator line.",
            },
            ApiRow {
                name: "input",
                signature: "Rgba",
                default_value: "#23272e / #d6dbe2",
                description: "Unfocused text input frame border.",
            },
            ApiRow {
                name: "card",
                signature: "Rgba",
                default_value: "#1f2226 / #e2e5ea",
                description: "Card outer hairline border.",
            },
        ],
    },
    ApiSection {
        id: "text-tokens",
        title: "TextTokens",
        rows: &[
            ApiRow {
                name: "primary",
                signature: "Rgba",
                default_value: "#eceef2 / #181a1f",
                description: "Headings, active labels, and primary content.",
            },
            ApiRow {
                name: "secondary",
                signature: "Rgba",
                default_value: "#b5bbc7 / #525866",
                description: "Body copy, descriptions, and supporting UI text.",
            },
            ApiRow {
                name: "muted",
                signature: "Rgba",
                default_value: "#878d98 / #7b8191",
                description: "Metadata, placeholders, and inactive items.",
            },
            ApiRow {
                name: "disabled",
                signature: "Rgba",
                default_value: "#626975 / #a6abb8",
                description: "Non-interactive or loading control labels.",
            },
            ApiRow {
                name: "on_accent",
                signature: "Rgba",
                default_value: "#0b0d0f / #ffffff",
                description: "High-contrast foreground on solid accent fills.",
            },
        ],
    },
    ApiSection {
        id: "accent-tokens",
        title: "AccentTokens",
        rows: &[
            ApiRow {
                name: "accent",
                signature: "Rgba",
                default_value: "#6aa8ff / #4f8cff",
                description: "Primary intentional 10% action accent.",
            },
            ApiRow {
                name: "hover",
                signature: "Rgba",
                default_value: "#84b8ff / #6ca2ff",
                description: "Hovered primary accent fill.",
            },
            ApiRow {
                name: "active",
                signature: "Rgba",
                default_value: "#4e95ff / #3c78e8",
                description: "Pressed primary accent fill.",
            },
            ApiRow {
                name: "soft",
                signature: "Rgba",
                default_value: "14% / 12% alpha",
                description: "Subtle tinted highlight for active rows.",
            },
            ApiRow {
                name: "selection",
                signature: "Rgba",
                default_value: "18% / 15% alpha",
                description: "Text and row selection wash.",
            },
        ],
    },
    ApiSection {
        id: "semantic-tokens",
        title: "SemanticTokens",
        rows: &[
            ApiRow {
                name: "neutral",
                signature: "SemanticShade",
                default_value: "solid / soft / border",
                description: "Neutral informational status palette.",
            },
            ApiRow {
                name: "success",
                signature: "SemanticShade",
                default_value: "solid / soft / border",
                description: "Healthy, running, and positive confirmations.",
            },
            ApiRow {
                name: "warning",
                signature: "SemanticShade",
                default_value: "solid / soft / border",
                description: "Pending, degraded, or caution states.",
            },
            ApiRow {
                name: "danger",
                signature: "SemanticShade",
                default_value: "solid / soft / border",
                description: "Destructive actions and error states.",
            },
            ApiRow {
                name: "info",
                signature: "SemanticShade",
                default_value: "solid / soft / border",
                description: "Informational telemetry and active highlights.",
            },
        ],
    },
    ApiSection {
        id: "orbit-theme-methods",
        title: "OrbitTheme Methods",
        rows: &[
            ApiRow {
                name: "OrbitTheme::dark()",
                signature: "fn() -> OrbitTheme",
                default_value: "ThemeMode::Dark",
                description: "Constructs the canonical Noir dark theme.",
            },
            ApiRow {
                name: "OrbitTheme::light()",
                signature: "fn() -> OrbitTheme",
                default_value: "ThemeMode::Light",
                description: "Constructs the canonical Noir light theme.",
            },
            ApiRow {
                name: "OrbitTheme::get(cx)",
                signature: "fn(&App) -> &OrbitTheme",
                default_value: "-",
                description: "Reads the registered global theme from GPUI App.",
            },
            ApiRow {
                name: "toggle_polarity(&self)",
                signature: "fn(&self) -> OrbitTheme",
                default_value: "-",
                description: "Flips Dark <-> Light while preserving typography.",
            },
            ApiRow {
                name: "style_card(el)",
                signature: "fn<E: Styled>(&self, E) -> E",
                default_value: "-",
                description: "Applies bg_card, 1px border.card, and radius.card.",
            },
            ApiRow {
                name: "style_control(el)",
                signature: "fn<E: Styled>(&self, E) -> E",
                default_value: "-",
                description: "Applies bg_elevated, 1px border.default, and radius.control.",
            },
            ApiRow {
                name: "style_overlay(el)",
                signature: "fn<E: Styled>(&self, E) -> E",
                default_value: "-",
                description: "Applies bg_overlay, 1px border.strong, and radius.card.",
            },
        ],
    },
];

const API_SPACING: &[ApiSection] = &[
    ApiSection {
        id: "spacing-tokens",
        title: "SpacingTokens",
        rows: &[
            ApiRow {
                name: "none",
                signature: "Pixels",
                default_value: "0px",
                description: "Zero spacing.",
            },
            ApiRow {
                name: "xs",
                signature: "Pixels",
                default_value: "4px",
                description: "Micro gap inside chips, badges, and tight rows.",
            },
            ApiRow {
                name: "sm",
                signature: "Pixels",
                default_value: "8px",
                description: "Compact spacing between sibling controls.",
            },
            ApiRow {
                name: "md",
                signature: "Pixels",
                default_value: "12px",
                description: "Standard gap inside cards and form rows.",
            },
            ApiRow {
                name: "lg",
                signature: "Pixels",
                default_value: "16px",
                description: "Default card inner padding.",
            },
            ApiRow {
                name: "xl",
                signature: "Pixels",
                default_value: "24px",
                description: "Section spacing and page padding.",
            },
            ApiRow {
                name: "xxl",
                signature: "Pixels",
                default_value: "32px",
                description: "Major vertical breathing room.",
            },
        ],
    },
    ApiSection {
        id: "radius-tokens",
        title: "RadiusTokens",
        rows: &[
            ApiRow {
                name: "none",
                signature: "Pixels",
                default_value: "0px",
                description: "Square corners.",
            },
            ApiRow {
                name: "control",
                signature: "Pixels",
                default_value: "6px",
                description: "Buttons, inputs, badges, and segmented tabs.",
            },
            ApiRow {
                name: "card",
                signature: "Pixels",
                default_value: "8px",
                description: "Cards, code panels, and overlays.",
            },
            ApiRow {
                name: "pill",
                signature: "Pixels",
                default_value: "9999px",
                description: "Status dots and full-pill elements.",
            },
        ],
    },
    ApiSection {
        id: "border-width-tokens",
        title: "BorderWidthTokens",
        rows: &[
            ApiRow {
                name: "hairline",
                signature: "Pixels",
                default_value: "1px",
                description: "Crisp structural divider and default control border.",
            },
            ApiRow {
                name: "focus",
                signature: "Pixels",
                default_value: "2px",
                description: "Active tab underline and focused input ring.",
            },
        ],
    },
];

const API_TYPOGRAPHY: &[ApiSection] = &[
    ApiSection {
        id: "typography-tokens",
        title: "TypographyTokens",
        rows: &[
            ApiRow {
                name: "ui_family",
                signature: "SharedString",
                default_value: "Inter Variable*",
                description: "Bundled UI font family (*Inter Variable Text on Windows).",
            },
            ApiRow {
                name: "mono_family",
                signature: "SharedString",
                default_value: "Geist Mono",
                description: "Monospace family with JetBrains Mono / Consolas fallbacks.",
            },
            ApiRow {
                name: "size_3xs",
                signature: "TypographyScaleStep",
                default_value: "10px / 12px",
                description: "Shortcut chips and micro metadata.",
            },
            ApiRow {
                name: "size_2xs",
                signature: "TypographyScaleStep",
                default_value: "11px / 14px",
                description: "Tooltips and compact category labels.",
            },
            ApiRow {
                name: "size_xs",
                signature: "TypographyScaleStep",
                default_value: "12px / 16px",
                description: "Badges, tabs, sm controls, and code blocks.",
            },
            ApiRow {
                name: "size_sm",
                signature: "TypographyScaleStep",
                default_value: "13px / 18px",
                description: "Default md controls and UI body text.",
            },
            ApiRow {
                name: "size_base",
                signature: "TypographyScaleStep",
                default_value: "14px / 20px",
                description: "Primary readable prose and card titles.",
            },
            ApiRow {
                name: "size_lg",
                signature: "TypographyScaleStep",
                default_value: "16px / 24px",
                description: "Section headings.",
            },
            ApiRow {
                name: "size_xl",
                signature: "TypographyScaleStep",
                default_value: "18px / 24px",
                description: "Page display headings.",
            },
            ApiRow {
                name: "control_height_sm",
                signature: "Pixels",
                default_value: "32px",
                description: "Compact Button, Input, and Underline Tabs height.",
            },
            ApiRow {
                name: "control_height_md",
                signature: "Pixels",
                default_value: "36px",
                description: "Default Button and Input height.",
            },
        ],
    },
    ApiSection {
        id: "typography-helpers",
        title: "Helpers & Methods",
        rows: &[
            ApiRow {
                name: "ui_font(weight)",
                signature: "fn(&self, FontWeight) -> Font",
                default_value: "Normal",
                description: "Proportional UI font for labels and prose.",
            },
            ApiRow {
                name: "tabular_ui_font(weight)",
                signature: "fn(&self, FontWeight) -> Font",
                default_value: "tnum = 1",
                description: "UI font with tabular numerals for counters and KPIs.",
            },
            ApiRow {
                name: "mono_font(weight)",
                signature: "fn(&self, FontWeight) -> Font",
                default_value: "tnum = 1",
                description: "Monospace code and technical column font.",
            },
            ApiRow {
                name: "apply_text_step(el, step)",
                signature: "fn<E: Styled>(E, TypographyScaleStep) -> E",
                default_value: "-",
                description: "Applies paired font_size and line_height together.",
            },
            ApiRow {
                name: "tabular_features()",
                signature: "fn() -> FontFeatures",
                default_value: "tnum = 1",
                description: "OpenType feature vector enabling fixed-width digits.",
            },
        ],
    },
];

const API_BUTTON: &[ApiSection] = &[
    ApiSection {
        id: "button-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Button::new(id, label)",
                signature: "fn(impl Into<ElementId>, impl Into<SharedString>) -> Self",
                default_value: "Secondary, Md",
                description: "Creates a button with required element ID and label.",
            },
            ApiRow {
                name: ".variant(v)",
                signature: "ButtonVariant",
                default_value: "Secondary",
                description: "Visual hierarchy: Primary, Secondary, Ghost, or Danger.",
            },
            ApiRow {
                name: ".size(s)",
                signature: "ButtonSize",
                default_value: "Md",
                description: "Vertical density and padding: Sm (32px) or Md (36px).",
            },
            ApiRow {
                name: ".disabled(b)",
                signature: "bool",
                default_value: "false",
                description: "Suppresses clicks and renders disabled tokens.",
            },
            ApiRow {
                name: ".loading(b)",
                signature: "bool",
                default_value: "false",
                description: "Shows loading indicator ring and blocks clicks.",
            },
            ApiRow {
                name: ".shortcut_hint(s)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Inline monospace shortcut chip inside the button.",
            },
            ApiRow {
                name: ".tooltip(t)",
                signature: "Tooltip",
                default_value: "None",
                description: "Attaches a hover Orbit Tooltip overlay.",
            },
            ApiRow {
                name: ".on_click(f)",
                signature: "Fn(&ClickEvent, &mut Window, &mut App) + 'static",
                default_value: "None",
                description: "Click callback fired only when is_interactive() is true.",
            },
            ApiRow {
                name: ".is_interactive(&self)",
                signature: "fn(&self) -> bool",
                default_value: "true",
                description: "Returns true when neither disabled nor loading.",
            },
        ],
    },
    ApiSection {
        id: "button-types",
        title: "Enums & Types",
        rows: &[
            ApiRow {
                name: "ButtonVariant",
                signature: "Primary | Secondary | Ghost | Danger",
                default_value: "Secondary",
                description: "Controls fill, border, hover, and foreground tokens.",
            },
            ApiRow {
                name: "ButtonSize",
                signature: "Sm | Md",
                default_value: "Md",
                description: "Maps to control_height_sm (32px) or control_height_md (36px).",
            },
            ApiRow {
                name: "ButtonStyle",
                signature: "{ bg, hover_bg, active_bg, fg, border, shortcut_bg, shortcut_fg }",
                default_value: "-",
                description: "Resolved token struct returned by resolve_button_style.",
            },
            ApiRow {
                name: "ButtonClickHandler",
                signature: "Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>",
                default_value: "-",
                description: "Shared click callback type alias.",
            },
        ],
    },
    ApiSection {
        id: "button-helpers",
        title: "Style Helpers",
        rows: &[ApiRow {
            name: "resolve_button_style",
            signature: "const fn(ButtonVariant, bool, bool, &OrbitTheme) -> ButtonStyle",
            default_value: "-",
            description: "Pure token resolver for tests and custom renderers.",
        }],
    },
];

const API_INPUT: &[ApiSection] = &[
    ApiSection {
        id: "input-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Input::new(id, state)",
                signature: "fn(impl Into<ElementId>, &Entity<InputState>) -> Self",
                default_value: "Md",
                description: "Creates a single-line input bound to an InputState entity.",
            },
            ApiRow {
                name: ".size(s)",
                signature: "InputSize",
                default_value: "Md",
                description: "Input height and padding: Sm (32px) or Md (36px).",
            },
            ApiRow {
                name: ".disabled(b)",
                signature: "bool",
                default_value: "false",
                description: "Disables focus, typing, and clear interaction.",
            },
            ApiRow {
                name: ".clearable(b)",
                signature: "bool",
                default_value: "false",
                description: "Shows inline × button when text is non-empty.",
            },
            ApiRow {
                name: ".prefix_text(s)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Muted leading label inside the input frame.",
            },
            ApiRow {
                name: ".shortcut_hint(s)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Trailing shortcut chip shown when empty.",
            },
            ApiRow {
                name: ".on_clear(f)",
                signature: "Fn(&mut Window, &mut App) + 'static",
                default_value: "None",
                description: "Callback invoked after the clear button clears the field.",
            },
        ],
    },
    ApiSection {
        id: "input-types",
        title: "Enums & Types",
        rows: &[
            ApiRow {
                name: "InputSize",
                signature: "Sm | Md",
                default_value: "Md",
                description: "Height and horizontal padding density.",
            },
            ApiRow {
                name: "InputState",
                signature: "struct (implements Focusable)",
                default_value: "-",
                description: "Holds FocusHandle, current value, and placeholder text.",
            },
            ApiRow {
                name: "InputStyle",
                signature: "{ bg, border_color, border_width, text_color }",
                default_value: "-",
                description: "Resolved styling for focused, idle, and disabled states.",
            },
            ApiRow {
                name: "InputClearHandler",
                signature: "Rc<dyn Fn(&mut Window, &mut App)>",
                default_value: "-",
                description: "Shared clear callback type alias.",
            },
        ],
    },
    ApiSection {
        id: "input-helpers",
        title: "State & Style Helpers",
        rows: &[
            ApiRow {
                name: "create_input_state",
                signature: "fn(placeholder, &mut Window, &mut App) -> Entity<InputState>",
                default_value: "-",
                description: "Allocates a new InputState entity with optional placeholder.",
            },
            ApiRow {
                name: "clear_input",
                signature: "fn(&Entity<InputState>, &mut Window, &mut App)",
                default_value: "-",
                description: "Clears text value and notifies observers.",
            },
            ApiRow {
                name: "focus_input",
                signature: "fn(&Entity<InputState>, &mut Window, &mut App)",
                default_value: "-",
                description: "Transfers keyboard focus to the input state.",
            },
            ApiRow {
                name: "input_focus_handle",
                signature: "fn(&Entity<InputState>, &App) -> FocusHandle",
                default_value: "-",
                description: "Clones the GPUI FocusHandle backing the input.",
            },
            ApiRow {
                name: "resolve_input_style",
                signature: "const fn(bool, bool, &OrbitTheme) -> InputStyle",
                default_value: "-",
                description: "Pure style resolver for focused/disabled input states.",
            },
        ],
    },
];

const API_SEARCH_INPUT: &[ApiSection] = &[
    ApiSection {
        id: "search-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "SearchInput::new(id, state)",
                signature: "fn(impl Into<ElementId>, &Entity<InputState>) -> Self",
                default_value: "prefix: Search, clearable: true",
                description: "Preconfigured search input wrapping Input.",
            },
            ApiRow {
                name: ".size(s)",
                signature: "InputSize",
                default_value: "Md",
                description: "Search input density: Sm (32px) or Md (36px).",
            },
            ApiRow {
                name: ".disabled(b)",
                signature: "bool",
                default_value: "false",
                description: "Disables editing and clear button.",
            },
            ApiRow {
                name: ".clearable(b)",
                signature: "bool",
                default_value: "true",
                description: "Overrides whether the × clear button is enabled.",
            },
            ApiRow {
                name: ".shortcut_hint(s)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Trailing shortcut hint chip (e.g. \"/\" or \"⌘K\").",
            },
            ApiRow {
                name: ".on_clear(f)",
                signature: "Fn(&mut Window, &mut App) + 'static",
                default_value: "None",
                description: "Callback invoked after clearing the query.",
            },
            ApiRow {
                name: ".is_clearable(&self)",
                signature: "fn(&self) -> bool",
                default_value: "true",
                description: "Inspects whether clearable mode is enabled.",
            },
            ApiRow {
                name: ".shortcut(&self)",
                signature: "fn(&self) -> Option<&str>",
                default_value: "None",
                description: "Returns the configured shortcut hint string.",
            },
        ],
    },
    ApiSection {
        id: "search-helpers",
        title: "State Helpers",
        rows: &[
            ApiRow {
                name: "create_input_state",
                signature: "fn(placeholder, &mut Window, &mut App) -> Entity<InputState>",
                default_value: "-",
                description: "Creates the backing InputState entity.",
            },
            ApiRow {
                name: "clear_input",
                signature: "fn(&Entity<InputState>, &mut Window, &mut App)",
                default_value: "-",
                description: "Programmatically clears the search query.",
            },
            ApiRow {
                name: "focus_input",
                signature: "fn(&Entity<InputState>, &mut Window, &mut App)",
                default_value: "-",
                description: "Programmatically focuses the search bar (e.g. on /).",
            },
        ],
    },
];

const API_BADGE: &[ApiSection] = &[
    ApiSection {
        id: "badge-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Badge::new(label)",
                signature: "fn(impl Into<SharedString>) -> Self",
                default_value: "Neutral, Soft",
                description: "Creates a soft neutral badge with label.",
            },
            ApiRow {
                name: ".tone(t)",
                signature: "StatusTone",
                default_value: "Neutral",
                description: "Semantic tone mapped to OrbitTheme::semantic.",
            },
            ApiRow {
                name: ".variant(v)",
                signature: "BadgeVariant",
                default_value: "Soft",
                description: "Presentation style: Soft, Outline, or Inline.",
            },
            ApiRow {
                name: ".with_dot(b)",
                signature: "bool",
                default_value: "false",
                description: "Prepends a leading 6px StatusDot.",
            },
            ApiRow {
                name: ".tabular(b)",
                signature: "bool",
                default_value: "false",
                description: "Switches to tabular_ui_font (tnum = 1) for counters.",
            },
        ],
    },
    ApiSection {
        id: "badge-types",
        title: "Enums & Types",
        rows: &[
            ApiRow {
                name: "StatusTone",
                signature: "Neutral | Success | Warning | Danger | Info",
                default_value: "Neutral",
                description: "Five semantic status roles.",
            },
            ApiRow {
                name: "BadgeVariant",
                signature: "Soft | Outline | Inline",
                default_value: "Soft",
                description: "Background fill and border chrome style.",
            },
            ApiRow {
                name: "BadgeStyle",
                signature: "{ dot_color, text_color, bg_color, border_color }",
                default_value: "-",
                description: "Resolved token struct for Badge rendering.",
            },
        ],
    },
    ApiSection {
        id: "badge-helpers",
        title: "Style Helpers",
        rows: &[
            ApiRow {
                name: "resolve_badge_style",
                signature: "const fn(StatusTone, BadgeVariant, &OrbitTheme) -> BadgeStyle",
                default_value: "-",
                description: "Resolves foreground, background, and border colors.",
            },
            ApiRow {
                name: "resolve_status_shade",
                signature: "const fn(StatusTone, &OrbitTheme) -> SemanticShade",
                default_value: "-",
                description: "Maps a StatusTone to its SemanticShade triplet.",
            },
        ],
    },
];

const API_STATUS_DOT: &[ApiSection] = &[
    ApiSection {
        id: "status-dot-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "StatusDot::new(tone)",
                signature: "fn(StatusTone) -> Self",
                default_value: "6px, pulse: false",
                description: "Creates a circular semantic indicator dot.",
            },
            ApiRow {
                name: ".tone(t)",
                signature: "StatusTone",
                default_value: "-",
                description: "Updates the semantic status tone.",
            },
            ApiRow {
                name: ".size(px)",
                signature: "Pixels",
                default_value: "px(6.0)",
                description: "Sets the diameter of the inner solid dot.",
            },
            ApiRow {
                name: ".pulse_ring(b)",
                signature: "bool",
                default_value: "false",
                description: "Wraps the dot in a translucent outer halo ring.",
            },
        ],
    },
    ApiSection {
        id: "status-dot-helpers",
        title: "Style Helpers",
        rows: &[ApiRow {
            name: "resolve_status_shade",
            signature: "const fn(StatusTone, &OrbitTheme) -> SemanticShade",
            default_value: "-",
            description: "Maps a StatusTone to solid, soft, and border colors.",
        }],
    },
];

const API_TABS: &[ApiSection] = &[
    ApiSection {
        id: "tabs-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Tabs::new(id)",
                signature: "fn(impl Into<ElementId>) -> Self",
                default_value: "Underline",
                description: "Creates an empty Underline tab strip.",
            },
            ApiRow {
                name: ".items(iter)",
                signature: "impl IntoIterator<Item = TabItem>",
                default_value: "[]",
                description: "Replaces the list of tabs.",
            },
            ApiRow {
                name: ".item(item)",
                signature: "TabItem",
                default_value: "-",
                description: "Appends a single TabItem.",
            },
            ApiRow {
                name: ".active_id(id)",
                signature: "impl Into<SharedString>",
                default_value: "\"\"",
                description: "Highlights the matching tab ID as active.",
            },
            ApiRow {
                name: ".variant(v)",
                signature: "TabVariant",
                default_value: "Underline",
                description: "Visual style: Underline or Segmented.",
            },
            ApiRow {
                name: ".on_select(f)",
                signature: "Fn(&SharedString, &mut Window, &mut App) + 'static",
                default_value: "None",
                description: "Callback fired when an enabled tab is clicked.",
            },
        ],
    },
    ApiSection {
        id: "tabs-item-builders",
        title: "TabItem Builders",
        rows: &[
            ApiRow {
                name: "TabItem::new(id, label)",
                signature: "fn(impl Into<SharedString>, impl Into<SharedString>) -> Self",
                default_value: "enabled",
                description: "Creates an enabled tab entry.",
            },
            ApiRow {
                name: ".badge(label)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Attaches a trailing tabular count badge.",
            },
            ApiRow {
                name: ".disabled(b)",
                signature: "bool",
                default_value: "false",
                description: "Prevents selection and dims tab typography.",
            },
            ApiRow {
                name: ".tooltip(text)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Attaches a hover Orbit Tooltip to the tab.",
            },
        ],
    },
    ApiSection {
        id: "tabs-types",
        title: "Enums & Style Helpers",
        rows: &[
            ApiRow {
                name: "TabVariant",
                signature: "Underline | Segmented",
                default_value: "Underline",
                description: "Tab strip layout and active indicator style.",
            },
            ApiRow {
                name: "TabStyle",
                signature: "{ bg, hover_bg, fg, indicator_color, border_color }",
                default_value: "-",
                description: "Resolved token struct for a single tab item.",
            },
            ApiRow {
                name: "TabSelectHandler",
                signature: "Rc<dyn Fn(&SharedString, &mut Window, &mut App)>",
                default_value: "-",
                description: "Shared tab selection callback type alias.",
            },
            ApiRow {
                name: "resolve_tab_style",
                signature: "const fn(bool, bool, TabVariant, &OrbitTheme) -> TabStyle",
                default_value: "-",
                description: "Pure style resolver for tab states.",
            },
        ],
    },
];

const API_TOOLTIP: &[ApiSection] = &[
    ApiSection {
        id: "tooltip-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Tooltip::new(text)",
                signature: "fn(impl Into<SharedString>) -> Self",
                default_value: "max_w: 360px",
                description: "Creates a tooltip with Orbit UI typography.",
            },
            ApiRow {
                name: "Tooltip::truncated(text)",
                signature: "fn(impl Into<SharedString>) -> Self",
                default_value: "max_w: 480px",
                description: "Wider tooltip for untruncated resource strings.",
            },
            ApiRow {
                name: ".shortcut(s)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Appends a keyboard shortcut hint chip.",
            },
            ApiRow {
                name: ".monospace(b)",
                signature: "bool",
                default_value: "false",
                description: "Uses mono_font with tabular numerals enabled.",
            },
            ApiRow {
                name: ".max_width(px)",
                signature: "Pixels",
                default_value: "px(360.0)",
                description: "Sets max line width before wrapping.",
            },
        ],
    },
    ApiSection {
        id: "tooltip-helpers",
        title: "Helper Functions",
        rows: &[ApiRow {
            name: "tooltip_view(tooltip)",
            signature: "fn(Tooltip) -> impl Fn(&mut Window, &mut App) -> AnyView",
            default_value: "-",
            description: "Adapts Tooltip for GPUI .tooltip(...) closures.",
        }],
    },
];

const API_GLASS: &[ApiSection] = &[
    ApiSection {
        id: "glass-builders",
        title: "GlassSurface Builders",
        rows: &[
            ApiRow {
                name: "GlassSurface::with_tier(t)",
                signature: "fn(GlassTier) -> Self",
                default_value: "Floating",
                description: "Creates a translucent glass container at Subtle, Floating, Elevated, or Pill tier.",
            },
            ApiRow {
                name: ".lift(f)",
                signature: "f32 (0.0..=1.0)",
                default_value: "0.0",
                description: "Spring-driven elevation factor brightening specular rims and expanding outer halo.",
            },
            ApiRow {
                name: ".accent_tint(rgba)",
                signature: "Rgba",
                default_value: "None",
                description: "Blends an optional accent or semantic tint into the surface and rim.",
            },
        ],
    },
    ApiSection {
        id: "glass-config",
        title: "GlassConfig & Backdrop",
        rows: &[
            ApiRow {
                name: "GlassConfig::default()",
                signature: "GlassConfig",
                default_value: "tint: 0.50, shadows: 0.50, corners: 0.50, border: Off",
                description: "Balanced frosted glass configuration shared across all Orbit UI controls.",
            },
            ApiRow {
                name: "GlassConfig::flat()",
                signature: "GlassConfig",
                default_value: "tint: 1.0, shadows: 0.0, corners: 0.25",
                description: "Crisp opaque-friendly preset when paired with GlassBackgroundMode::Solid.",
            },
            ApiRow {
                name: "GlassBackgroundMode::apply_to_window",
                signature: "fn(self, &mut Window)",
                default_value: "Live",
                description: "Safely applies Live Acrylic, Wallpaper, or Solid backdrop on Windows 11.",
            },
        ],
    },
];

const API_MOTION: &[ApiSection] = &[
    ApiSection {
        id: "motion-types",
        title: "SpringValue & MotionClock",
        rows: &[
            ApiRow {
                name: "SpringValue::new(v, cfg)",
                signature: "fn(f32, SpringConfig) -> Self",
                default_value: "SNAPPY",
                description: "240Hz substepped 1D damped spring preserving momentum when interrupted.",
            },
            ApiRow {
                name: ".set_target(t) / .impulse(dv)",
                signature: "fn(&mut self, f32)",
                default_value: "-",
                description: "Retargets smoothly or injects instantaneous velocity without position jumps.",
            },
            ApiRow {
                name: "MotionClock::tick_with_preference",
                signature: "fn(&mut self, &mut [&mut SpringValue], MotionPreference, &Window, &App) -> bool",
                default_value: "System",
                description: "Steps active springs once per frame and snaps when reduced motion is active.",
            },
            ApiRow {
                name: "MotionClock::tick_for_view",
                signature: "fn(&mut self, &mut [&mut SpringValue], MotionPreference, EntityId, &Window, &App) -> bool",
                default_value: "System",
                description: "Steps springs and notifies an explicit target view on the next frame (safe in deferred overlays).",
            },
        ],
    },
    ApiSection {
        id: "hover-highlight-api",
        title: "HoverHighlight & HoverHighlightGroup",
        rows: &[
            ApiRow {
                name: "HoverHighlight / HoverHighlightRect / HoverHighlightPhase",
                signature: "5-spring (x, y, width, height, opacity) state machine",
                default_value: "Hidden",
                description: "Snaps geometry on first entry (never flying from (0,0)), glides with preserved momentum, and fades out in place on leave.",
            },
            ApiRow {
                name: "HoverHighlightGroup::use_keyed / from_state",
                signature: "fn(id, &mut Window, &mut App) -> Self",
                default_value: "clear_on_leave(true)",
                description: "Ergonomic GPUI container helper painting a scroll-invariant gliding pill behind tracked rows.",
            },
            ApiRow {
                name: ".container / .track_item / .track_item_with_hover / .sync_target",
                signature: "Fluent builder + single-on_hover item tracker",
                default_value: "theme.surface.bg_hover",
                description: "Wires hover & keyboard highlight tracking without duplicate GPUI on_hover listeners.",
            },
        ],
    },
];

const API_SEGMENTED: &[ApiSection] = &[
    ApiSection {
        id: "segmented-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "SegmentedControl::new(id, sel, opts)",
                signature: "fn(id, selected_id, IntoIterator<Item = SegmentOption>) -> Self",
                default_value: "auto-width",
                description: "Creates a glass pill segmented control.",
            },
            ApiRow {
                name: ".item_width(px) + .indicator_progress(f)",
                signature: "(Pixels, f32)",
                default_value: "None",
                description: "Enables fixed-width segments with a spring-gliding active pill.",
            },
            ApiRow {
                name: ".on_select(cb)",
                signature: "Fn(&SharedString, &mut Window, &mut App)",
                default_value: "None",
                description: "Invoked with the clicked segment option id.",
            },
        ],
    },
];

const API_SETTING_ROW: &[ApiSection] = &[
    ApiSection {
        id: "setting-row-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "SettingRow::new(title)",
                signature: "fn(impl Into<SharedString>) -> Self",
                default_value: "Subtle glass",
                description: "Creates a two-column frosted preference row.",
            },
            ApiRow {
                name: ".subtitle(text)",
                signature: "impl Into<SharedString>",
                default_value: "None",
                description: "Adds a secondary muted description line beneath the title.",
            },
            ApiRow {
                name: ".control(el)",
                signature: "impl IntoElement",
                default_value: "None",
                description: "Sets the right-aligned interactive control.",
            },
        ],
    },
];

const API_SLIDER: &[ApiSection] = &[
    ApiSection {
        id: "slider-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Slider::new(id, value)",
                signature: "fn(id, f32) -> Self",
                default_value: "Knob, 180px",
                description: "Creates a normalized 0.0..=1.0 interactive slider.",
            },
            ApiRow {
                name: ".variant(v)",
                signature: "SliderVariant (Knob | Capsule)",
                default_value: "Knob",
                description: "Selects circular floating knob or filled capsule bar styling.",
            },
            ApiRow {
                name: ".on_change(cb)",
                signature: "Fn(&f32, &mut Window, &mut App)",
                default_value: "None",
                description: "Invoked continuously while clicking or dragging across the track.",
            },
        ],
    },
];

const API_SWITCH: &[ApiSection] = &[
    ApiSection {
        id: "switch-builders",
        title: "Props & Builders",
        rows: &[
            ApiRow {
                name: "Switch::new(id, checked)",
                signature: "fn(id, bool) -> Self",
                default_value: "false",
                description: "Creates a pill boolean toggle styled with active accent fill.",
            },
            ApiRow {
                name: ".progress(f)",
                signature: "f32 (0.0..=1.0)",
                default_value: "checked ? 1.0 : 0.0",
                description: "Optional spring-driven position for smooth thumb animation.",
            },
            ApiRow {
                name: ".on_toggle(cb)",
                signature: "Fn(&bool, &mut Window, &mut App)",
                default_value: "None",
                description: "Invoked with the toggled boolean value on click.",
            },
        ],
    },
];

const API_CHECKBOX: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "Checkbox::new(id)", signature: "fn(id) -> Self", default_value: "unchecked, Md", description: "Creates a tri-state checkbox." },
        ApiRow { name: ".checked(bool) / .indeterminate(bool)", signature: "bool", default_value: "false", description: "Controls checked or partial selection indicator." },
        ApiRow { name: ".on_change(cb)", signature: "Fn(&bool, &mut Window, &mut App)", default_value: "None", description: "Invoked with the toggled boolean on click." },
    ],
}];

const API_ALERT: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "Alert::info/success/warning/danger", signature: "fn(id, message) -> Self", default_value: "Info, Md", description: "Constructs a semantic alert card." },
        ApiRow { name: ".banner(bool)", signature: "bool", default_value: "false", description: "Renders as a full-width top workspace banner." },
        ApiRow { name: ".on_close(cb)", signature: "Fn(&ClickEvent, &mut Window, &mut App)", default_value: "None", description: "Shows a dismiss button invoking cb." },
    ],
}];

const API_SPINNER: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "Spinner::new()", signature: "fn() -> Self", default_value: "Sm (16px)", description: "Creates an animated vector arc spinner." },
        ApiRow { name: ".size(SpinnerSize)", signature: "Xs | Sm | Md | Lg", default_value: "Sm", description: "Sets diameter and stroke width." },
        ApiRow { name: ".color(Rgba)", signature: "Rgba", default_value: "theme.accent.accent", description: "Overrides foreground arc color." },
    ],
}];

const API_PROGRESS: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "ProgressBar::new(id).value(pct)", signature: "f32 (0.0..=100.0)", default_value: "0.0, Sm", description: "Horizontal bar with clamped percentage and indeterminate .loading(bool)." },
        ApiRow { name: "ProgressRing::new(id).value(pct)", signature: "f32 (0.0..=100.0)", default_value: "0.0, 48px", description: "Circular vector ring supporting .diameter(Pixels) and .loading(bool)." },
    ],
}];

const API_EMPTY_STATE: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "EmptyState::new(title)", signature: "fn(title) -> Self", default_value: "compact=false", description: "Centered glass empty state with .description(), .icon(), and .action()." },
    ],
}];

const API_COPY_BUTTON: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "CopyButton::new(id)", signature: "fn(id) -> Self", default_value: "Ghost, Xs", description: "Writes .value(...) or lazy .value_fn(...) to clipboard on click." },
        ApiRow { name: ".on_copied(cb)", signature: "Fn(SharedString, &mut Window, &mut App)", default_value: "None", description: "Invoked after clipboard write." },
    ],
}];

const API_DESCRIPTION_LIST: &[ApiSection] = &[ApiSection {
    id: "primitive-builders",
    title: "Props & Builders",
    rows: &[
        ApiRow { name: "DescriptionList::new()", signature: "fn() -> Self", default_value: "columns=1, bordered=true", description: "Structured key-value table with .item(DescriptionItem)." },
        ApiRow { name: "DescriptionItem::new(label)", signature: "fn(label) -> Self", default_value: "—", description: "Accepts .value_text(str), .monospace(bool), or .value_element(el)." },
    ],
}];

pub fn page_api_sections(page: PageId) -> &'static [ApiSection] {
    match page {
        PageId::Overview => &[],
        PageId::Colors => API_COLORS,
        PageId::Spacing => API_SPACING,
        PageId::Typography => API_TYPOGRAPHY,
        PageId::Glass => API_GLASS,
        PageId::Motion => API_MOTION,
        PageId::Overlays => API_OVERLAYS,
        PageId::Button => API_BUTTON,
        PageId::Input => API_INPUT,
        PageId::SearchInput => API_SEARCH_INPUT,
        PageId::Badge => API_BADGE,
        PageId::StatusDot => API_STATUS_DOT,
        PageId::Tabs => API_TABS,
        PageId::Tooltip => API_TOOLTIP,
        PageId::SegmentedControl => API_SEGMENTED,
        PageId::SettingRow => API_SETTING_ROW,
        PageId::Slider => API_SLIDER,
        PageId::Switch => API_SWITCH,
        PageId::Checkbox => API_CHECKBOX,
        PageId::Alert => API_ALERT,
        PageId::Spinner => API_SPINNER,
        PageId::Progress => API_PROGRESS,
        PageId::EmptyState => API_EMPTY_STATE,
        PageId::CopyButton => API_COPY_BUTTON,
        PageId::DescriptionList => API_DESCRIPTION_LIST,
    }
}

const API_OVERLAYS: &[ApiSection] = &[ApiSection {
    id: "overlays-builders",
    title: "Overlays & Modal Settings",
    rows: &[
        ApiRow {
            name: "resolve_overlay_scrim(theme)",
            signature: "fn(&OrbitTheme) -> Rgba",
            default_value: "polarity + tint aware",
            description: "Computes modal backdrop scrim alpha for Dialog, AlertDialog, and Sheet.",
        },
        ApiRow {
            name: "SettingsLayout::in_closable_dialog",
            signature: "fn(self, bool) -> Self",
            default_value: "false",
            description: "Reserves 52px right header inset so Reset aligns cleanly beside Dialog's × close button.",
        },
    ],
}];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_catalog_contains_all_pages_with_unique_ids() {
        assert_eq!(CATALOG.len(), PageId::ALL.len());
        let mut seen = HashSet::new();
        for entry in CATALOG {
            assert!(seen.insert(entry.id), "duplicate PageId: {:?}", entry.id);
            let expected_api = entry.id != PageId::Overview;
            assert_eq!(entry.supports_api_tab, expected_api);
        }
        for &id in PageId::ALL {
            assert!(seen.contains(&id), "missing PageId: {id:?}");
            assert_eq!(catalog_entry(id).id, id);
        }
    }

    #[test]
    fn test_filter_catalog_case_insensitive_and_omits_empty_groups() {
        let all = filter_catalog("");
        assert_eq!(all.len(), 3);
        let total: usize = all.iter().map(|(_, entries)| entries.len()).sum();
        assert_eq!(total, PageId::ALL.len());

        let tabs = filter_catalog("TAB");
        assert_eq!(tabs.len(), 2);
        assert!(
            tabs.iter()
                .flat_map(|(_, entries)| entries.iter())
                .any(|entry| entry.id == PageId::Tabs)
        );

        let tnum = filter_catalog("tnum");
        assert!(
            tnum.iter()
                .flat_map(|(_, entries)| entries.iter())
                .any(|entry| entry.id == PageId::Typography)
        );

        let empty = filter_catalog("zzzz-nonexistent");
        assert!(empty.is_empty());
    }

    #[test]
    fn test_page_toc_has_non_empty_monotonic_indices_for_all_pages_and_tabs() {
        for &page in PageId::ALL {
            let tabs: &[PageTab] = if catalog_entry(page).supports_api_tab {
                &[PageTab::Examples, PageTab::Api]
            } else {
                &[PageTab::Examples]
            };

            for &tab in tabs {
                let toc = page_toc(page, tab);
                assert!(!toc.is_empty(), "empty TOC for {page:?} / {tab:?}");
                let mut seen_ids = HashSet::new();
                let mut prev_index = 0usize;
                for item in toc {
                    assert!(
                        seen_ids.insert(item.id),
                        "duplicate TOC id {} on {page:?}/{tab:?}",
                        item.id
                    );
                    assert!(
                        item.child_index > prev_index,
                        "non-monotonic child_index on {page:?}/{tab:?}: {} <= {}",
                        item.child_index,
                        prev_index
                    );
                    prev_index = item.child_index;
                }
            }
        }
    }

    #[test]
    fn test_api_sections_present_for_all_non_overview_pages() {
        assert!(page_api_sections(PageId::Overview).is_empty());
        for &page in PageId::ALL {
            if page == PageId::Overview {
                continue;
            }
            let sections = page_api_sections(page);
            assert!(!sections.is_empty(), "missing API sections for {page:?}");
            for section in sections {
                assert!(
                    !section.rows.is_empty(),
                    "empty API section {} on {page:?}",
                    section.id
                );
            }
        }
    }
}
