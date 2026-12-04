# AGENTS.md

> Entry point for AI agents and contributors to `egui-kit`.
> Read this first, then the docs file you need.
> If a doc conflicts with the code, the code is right. Update the doc in
> the same change.
> Doc map and licensing: `docs/README.md`.

## 1. What this repo is

A standalone egui design system: themes, bundled Inter fonts, Lucide
icons, Win32-aligned widget wrappers, and a gallery example.

- Package: `egui-kit`; library name: `egui_kit`.
- egui 0.37, Rust 1.95 (MSRV), edition 2021, MIT-0.
- No dependency on any external application.
- The gallery in `examples/gallery.rs` is the executable contract and
  the manual smoke test.

## 2. Non-negotiables

- **No unsafe.** `unsafe_code = deny`; `undocumented_unsafe_blocks =
  deny` in `Cargo.toml`. Do not add an exception.
- **No application dependency.** Direct dependencies stay limited to
  the egui ecosystem plus `log`. Dev-only: `eframe`, `env_logger`.
  Never couple the library to an application.
- **egui-compatible API.** The public API matches egui for the default
  path. The only required call-site change is the namespace swap:
  `egui::Foo` -> `widgets::Foo`, `ui.foo(...)` -> `widgets::foo(ui, ...)`.
- **Behavior belongs in the wrapper.** Win32 fixes live inside the
  widget, never at call sites.
- **No new required parameters.** New options are builder methods or
  opts-struct fields with a `Default`.
- **Respect enabled state.** A `Widget` implementation must compose with
  `Ui::add_enabled` / `Ui::add_sized`; check `ui.is_enabled()` where
  painting state.
- **Colors come from the palette.** No color literals in widget code.
  See `docs/theme.md`.
- **Real bold is a font.** Use `theme::bold(size)`, never
  `RichText::strong()`. See `docs/theme.md`.
- **Keep the gallery and docs current.** Every new widget, option, or
  behavior change updates `examples/gallery.rs` and the relevant docs
  file in the same change.

## 3. Layout

```
src/lib.rs              module roots and re-exports
src/font.rs             embedded/system fonts, "Bold" family
src/icons.rs            Lucide icons, thread-local tint
src/theme/mod.rs        Theme, ThemePalette, apply, text helpers
src/theme/palettes.rs   one palette function per theme
src/theme/contrast.rs   WCAG contrast helpers
src/widgets/            one file per control; combo/ and selectable_table/
examples/gallery.rs     every widget and option, manual smoke test
assets/                 Inter.ttf, Inter-Bold.ttf, font license
docs/                   contracts and agent notes
```

## 4. Docs

| File | Read it for |
|---|---|
| `docs/widgets.md` | Widget contract, inventory, keyboard/focus, combos, tables, adding a widget |
| `docs/theme.md` | Palette roles, `apply` mapping, themes, fonts, icons |
| `docs/egui-0.37.md` | Pinned-version quirks and widget landmines |
| `docs/conventions.md` | Comment and doc style |
| `docs/development.md` | Verify commands, gallery smoke test, where to add code |
| `docs/README.md` | Doc map and licensing |

## 5. Verify

Run from the project root:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo test --doc
cargo doc --no-deps
cargo build --examples
cargo run --example gallery
```

`cargo run --example gallery` needs a display. The compile and test
commands are the headless checks.

## 6. Where to add

Short version. Full procedures and code locations: `docs/development.md`.

| Change | Home |
|---|---|
| Interactive control | `src/widgets/<name>.rs` + re-export + gallery + `docs/widgets.md` |
| Option on a control | Builder method or `Default` opts field |
| Win32 behavior fix | Inside the control's wrapper |
| Theme | `src/theme/mod.rs` + `src/theme/palettes.rs` + tests + `docs/theme.md` |
| Palette color | `src/theme/palettes.rs`, that theme's function |
| Warning color | `ThemePalette::warning_color` / `warning_color` in `src/theme/mod.rs` |
| Bold site | `.font(theme::bold(size))` |
| Icon | `src/icons.rs`, with `egui_lucide::Lucide` |
| Font | `src/font.rs` + `assets/` + font license |
| Table column kind | `selectable_table/columns.rs` + `compute_column_widths` |
| Table action | `selectable_table/mod.rs::TableAction` + every caller |

## 7. House style

- Comments and doc comments: `docs/conventions.md`.
- Docs: terse; bullets and tables over prose; one rule per line; link
  instead of restating.
- Tests: palette contrast and grouping tests in `src/theme/mod.rs` stay
  green. Add tests when changing contrast or width math.
- No TODO without a condition or owner.
- ASCII punctuation in prose. Proper nouns and UI glyphs are exempt.
