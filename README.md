# orbit-ui

Standalone GPUI DevTools UI component library and theme token engine built directly on `gpui` (`gpui-pre`).

## Features
- **Theme Token Engine**: Color palette, spacing scale (4pt/8pt), typography scale.
- **Layer 1 Atomic Controls**: `Badge`, `Button`, `Input`, `Tabs`, `Tooltip`.
- **Zero Domain Leakage**: Pure UI library with strict `clippy::unwrap_used` and `clippy::expect_used` lints.

## Development

Run unit tests:
```bash
cargo test
```

Run the interactive component gallery:
```bash
cargo run --example gallery
```
