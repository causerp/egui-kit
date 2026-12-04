# Development

## 1. Prerequisites

- Rust 1.95 or newer (egui 0.37's MSRV).
- A desktop session to run the gallery. Compilation and tests are
  headless.

egui-kit is a self-contained library.

## 2. Verify

Run from the project root:

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo test --doc
cargo doc --no-deps
cargo build --examples
```

Add `--locked` to the cargo commands for reproducible gallery builds.

`cargo doc --no-deps` must be warning-free. Use
`RUSTDOCFLAGS="-D warnings"` locally for the strict gate.

## 3. Gallery smoke test

`cargo run --example gallery` needs a display. Run this checklist after
widget, theme, font, or icon changes:

- Window opens with no host application or core.
- Theme switcher updates the whole window.
- Font switcher updates the whole window; `embedded`, `system`, and
  `default` all work.
- Icons render (image loaders installed) and follow the palette tint.
- Table: arrows, Home, End, Page Up/Down, Enter, and Space select and
  activate; header click sorts.
- Combo: Enter and Escape close the popup and return focus to the
  trigger; closed Up/Down steps values.
- Editable combo: Enter commits and clamps; blur reverts; presets apply.
- Focus follows pointer-down on buttons and checkboxes.
- A checkbox row is one tab stop and the whole row toggles it.
- Disabled controls do not fire.
- The event log shows the expected action for each interaction.

## 4. Where to add code

| Change | Home |
|---|---|
| Interactive control | `src/widgets/<name>.rs`; struct + free function; re-export from `widgets/mod.rs`; gallery section; `docs/widgets.md` |
| Custom control with no egui counterpart | Same, with an opts struct or builder methods and `Default` |
| New option on a control | Builder method or `Default` opts field; leave the free-function path untouched |
| Win32 behavior fix | Inside the control's wrapper |
| New theme | `src/theme/mod.rs` variant + `label`/`config_value`/`from_config`/`palette`; palette function in `src/theme/palettes.rs`; group entry; tests; [theme.md](theme.md) |
| Palette color | `src/theme/palettes.rs`, that theme's function; run contrast tests |
| Warning marker color | `warning_color` / `ThemePalette::warning_color` in `src/theme/mod.rs` |
| Bold site | `.font(theme::bold(size))` |
| Icon | `src/icons.rs`; use an `egui_lucide::Lucide` glyph |
| Font | `src/font.rs`; add the file under `assets/` and its license |
| Table column kind | `src/widgets/selectable_table/columns.rs`; extend `compute_column_widths` |
| Table action | `src/widgets/selectable_table/mod.rs::TableAction`; update every caller |
| Combo item variant | `src/widgets/combo/popup.rs`; update popup rendering and callers |
| Dialog action row | `right_aligned_button_row` in `src/widgets/button.rs`; call `ui.set_width` first |
| New direct dependency | `Cargo.toml`; check MSRV, license, and that it is not tied to an application |

Do not hand-roll table keyboard, header, scroll-to-row, or combo popup
behavior. Extend the existing widget.

## 5. Dependencies

Current direct dependencies:

- Runtime: `egui`, `egui_extras`, `egui-lucide`, `egui_native_look`,
  `log`.
- Dev only: `eframe`, `env_logger`.

Rules:

- Do not couple the library to an application.
- Keep runtime dependencies inside the egui ecosystem plus `log`.
- New dependencies need a reason, a license compatible with MIT-0, and
  an MSRV check.
- `cargo tree` must not show a second egui version after a bump.

## 6. Tests

- `src/theme/mod.rs` owns palette contrast, row/selection distinctness,
  group order, and Fusion behavior tests. Keep them green.
- `src/theme/contrast.rs` owns the WCAG math tests.
- Add a test when changing contrast, width math, or theme grouping.
- Widget rendering is covered by the gallery smoke test; there is no
  headless UI harness.

## 7. Egui upgrades

Follow [egui-0.37.md](egui-0.37.md), then:

1. Update `Cargo.toml` and the README MSRV if needed.
2. Re-run every command in section 2.
3. Run the gallery checklist in section 3.
4. Re-check table, combo, and focus behavior by hand.
5. Update or delete stale entries in [egui-0.37.md](egui-0.37.md).

## 8. Release and packaging

- Keep `Cargo.lock` in the repo for a reproducible gallery build.
- Profile settings belong to the consuming application; this manifest
  does not set `[profile.release]`.
- Keep build output and profile data out of version control.
