# egui-kit

An [egui](https://github.com/emilk/egui) design system: color themes,
bundled Inter fonts, Lucide icons, and Win32-aligned widget wrappers.

egui-kit is self-contained and does not depend on any external
application.

## What is included

- 19 built-in color themes, including a fixed light `Fusion` default and
  a `Native` theme that probes the OS palette. Themes can be saved and
  restored with `Theme::config_value` / `Theme::from_config`.
- Bundled Inter and Inter-Bold fonts, plus an optional system-font mode.
  Real bold text is available through `theme::bold(size)`.
- Lucide SVG icons, tinted from the active theme palette.
- Widgets that keep egui's call shape while fixing Win32 keyboard and
  focus behavior: focus follows pointer-down, arrow keys stay inside the
  focused control, custom controls activate on Enter/Space, and combo
  popups and tables have full keyboard navigation.
- A generic `SelectableTable` with sorting, ellipsized cells, row
  activation, and Tab/Shift+Tab hand-off.
- A gallery example that exercises every widget.

## Setup

Call this once when the app starts:

```rust
use egui_kit::theme::Theme;

fn configure(ctx: &egui::Context) {
    egui_kit::install_image_loaders(ctx);
    egui_kit::setup_fonts(ctx, "embedded"); // "system" or "default"
    egui_kit::apply(ctx, Theme::Fusion, false);
}
```

`install_image_loaders` is required for the SVG icons. The third argument
of `apply` is `system_dark`; it is only consulted by `Theme::Native`, which
otherwise probes the OS. Pass `ctx.input(|i| i.raw.system_theme == Some(egui::Theme::Dark))`
to follow the OS preference.

Then use the widgets inside a normal `eframe` app:

```rust
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui_kit::panel_frame_no_right(ctx))
            .show(ctx, |ui| {
                if egui_kit::widgets::button(ui, "Save").clicked() {
                    // ...
                }
            });
    }
}
```

### Fonts

`setup_fonts(ctx, choice)` accepts:

- `"embedded"` - use the bundled Inter body font (recommended).
- `"system"` - load the OS UI font, falling back to Inter if unavailable.
- `"default"` - keep egui's built-in Ubuntu-Light.

The bold family is always registered, so `theme::bold(size)` works in
every mode. egui's `RichText::strong()` only changes color, not weight;
use `theme::bold` for genuine bold text.

## Widgets

| Area | Exports |
| --- | --- |
| Buttons | `Button`, `button`, `small_button`, `button_min_width`, `right_aligned_button_row`, `right_aligned_group` |
| Toggles | `Checkbox`, `CheckboxRow`, `checkbox_row`, `radio_value`, `selectable_label`, `selectable_value` |
| Text and numbers | `TextEdit`, `text_edit_enter_committed`, `DragValue`, `Slider` |
| Combos | `ComboBox`, `select_combo`, `editable_combo`, `string_combo`, `ComboItem` |
| Tables | `SelectableTable`, `ColumnSpec`, `ColumnKind`, `TableAction`, `ellipsize`, `render_meta_cell` |
| Layout | `Label`, `LabeledRow`, `labeled_row`, `separator`, `spinner`, `render_chip` |
| Icons | `icons::set_icon_color`, `icons::button_icon`, `icons::button_icon_stroke` |
| Theme | `Theme`, `ThemePalette`, `apply`, `bold`, `warning_color`, `panel_frame_no_right` |

See [`docs/widgets.md`](docs/widgets.md) for the behavior contract and
the adding-a-widget checklist.

## Documentation

- [AGENTS.md](AGENTS.md) - entry point for contributors and AI agents.
- [docs/README.md](docs/README.md) - doc map and licensing.
- [docs/widgets.md](docs/widgets.md) - widget contract, inventory,
  keyboard/focus, combos, tables.
- [docs/theme.md](docs/theme.md) - palettes, themes, fonts, icons.
- [docs/egui-0.37.md](docs/egui-0.37.md) - pinned-version quirks.
- [docs/development.md](docs/development.md) - verify commands and
  edit-site map.
- [docs/conventions.md](docs/conventions.md) - comment and doc style.

## Gallery

The gallery runs without any host application code:

```sh
cargo run --example gallery
```

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo test --doc
cargo doc --no-deps
cargo build --examples
```

The minimum supported Rust version is 1.95, required by egui 0.37.

## License

egui-kit is licensed under [MIT-0](License.txt).

The bundled Inter fonts are licensed under the SIL Open Font License 1.1;
see [`assets/Inter-LICENSE.txt`](assets/Inter-LICENSE.txt). Inter is
copyright The Inter Project Authors.
