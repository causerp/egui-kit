# Theme, fonts, and icons

Target look: a Qt 5/6 desktop application, not an egui demo. Duckstation,
PCSX2, Dolphin, and Suyu are references. egui's defaults (rounded
corners, generous spacing, Ubuntu-Light, flat gray) are overridden.

Two concerns:

- **Color** - palette roles, one palette per theme.
- **Typography** - bold family, weak text, warning color.

Every painted color comes from a palette role. Widget code has no color
literals.

## 1. Palette fields

`ThemePalette` has:

| Field | Role | Used for |
|---|---|---|
| `dark` | flag | Picks `Visuals::dark()` vs `light()` as the base |
| `bg` | Window | Panels, windows, dialogs, chrome |
| `row_bg` | Base row | Base list-row surface for callers that paint rows |
| `stripe` | Alternate row / field | Text-entry/list contrast, alternating rows, inactive weak fill |
| `panel` | Base | Content panel, table body |
| `text` | Text | All text on `bg` and `panel` |
| `separator` | Hairline | 1 px borders and dividers |
| `button` | Button | Buttons at rest, table headers |
| `button_hover` | Hover | Pointer-over fill |
| `selection` | Highlight | Selected row/tab, checked box, focus, links |
| `selection_bg` | Selection background | Text selection and selected-row fill |

The table body uses the parent fill plus `stripe` for alternation;
`row_bg` is available to callers that paint their own rows.

## 2. `apply` mapping

`Theme::apply(ctx, theme, system_dark)` builds a `Visuals`, applies the
palette, sets both egui theme slots, and installs text styles and
spacing. It returns the resolved palette for callers that cache it.

| egui field | Value |
|---|---|
| `panel_fill`, `window_fill` | `bg` |
| `faint_bg_color`, `extreme_bg_color`, `code_bg_color` | `stripe` |
| `override_text_color` | `readable_text(stripe)` |
| `weak_text_alpha` | 0.75 |
| `hyperlink_color` | `selection` |
| `selection.bg_fill` | `selection_bg` |
| `selection.stroke.color` | `readable_text(selection_bg)` |
| `window_stroke`, every `widgets.*.bg_stroke` | `separator`, 1 px |
| `widgets.noninteractive.{bg,weak_bg}_fill` | `disabled_bg()` |
| `widgets.noninteractive.fg_stroke.color` | `readable_text(disabled_bg())` |
| `widgets.inactive.bg_fill` | `button` |
| `widgets.inactive.weak_bg_fill` | `stripe` |
| `widgets.inactive.fg_stroke.color` | `readable_text(button)` |
| `widgets.hovered.{bg,weak_bg}_fill` | `button_hover` |
| `widgets.hovered.fg_stroke.color` | `readable_text(button_hover)` |
| `widgets.active.{bg,weak_bg}_fill` | `selection` |
| `widgets.active.fg_stroke.color` | `readable_text(selection)` |
| `widgets.open.{bg,weak_bg}_fill` | `bg` |
| `widgets.open.fg_stroke.color` | `text` |

All widget states get a 2 px corner radius.

Text styles and spacing:

- Heading: bold 18.
- Body / Button: proportional 14.
- Monospace: monospace 14.
- Small: proportional 12.
- Item spacing `(6, 4)`, button padding `(8, 3)`, interact height 26.
- Scroll handle 36, bar width 12, fade strength 0.

## 3. Both slots must be set

`ctx.set_visuals()` writes only the slot matching `visuals.dark_mode`.
The other slot keeps egui defaults, so widgets that resolve to it fall
back to white-on-dark or dark-on-light.

`apply` writes both:

```rust
ctx.set_visuals_of(egui::Theme::Light, visuals.clone());
ctx.set_visuals_of(egui::Theme::Dark, visuals);
```

Our palettes decide light vs dark themselves. Both slots make the palette
authoritative.

## 4. Bold is a font, not a color

`.strong()` uses `visuals.strong_text_color()`, which is
`override_text_color`; in this system that is a visual no-op. Real bold
uses `theme::bold(size) -> FontId` at the `"Bold"` family registered by
`font::setup_fonts`.

- `TextStyle::Heading` = `theme::bold(18.0)`.
- Titles and emphasis = `theme::bold(14.0)`.
- Never use `.strong()`.

## 5. Readable text

Two helpers for text over non-theme backgrounds:

- `readable_text(bg)` returns `text` if it meets WCAG AA, otherwise
  near-white or near-black, whichever wins.
- `readable_text_over(fill)` composites a translucent fill over black and
  white first, then picks the candidate with the best worst-case contrast.

Use them on every widget that paints its own fill: selection text, table
header text, table cell text, chips, and overlays.

## 6. Warning markers

`warning_color(bg, panel)` returns an amber that stays legible against
both surfaces. It tries the standard amber first, then picks the better
of a darker and a lighter amber.

`ThemePalette::warning_color()` is the palette-bound form.

Use it for warning markers and error prefixes only.

## 7. Weak text

`weak_text_alpha = 0.75`. Same hue as `text`, visibly recessed.

Use for hints, status lines, counts, and cache status. Disabled controls
use `add_enabled` / `disabled_bg`, not weak text.

## 8. Panel frames and the right edge

`panel_frame_no_right(ctx)` builds a `CentralPanel` frame that:

- Sets `inner_margin.right = 0`, so a scrollbar reaches the window edge.
- Sets `outer_margin = ZERO`, so the fill extends to the parent rect.
- Resolves the frame from `ctx.style_of(theme)`, not the old `ctx.style()`.

Content that needs a right gutter wraps itself in a `Frame` with its own
right margin. The panel reaches the edge; the content keeps the gutter.

## 9. Text inside LayoutJobs

Every `TextFormat` in a `LayoutJob` gets an explicit color.
`TextFormat::default()` leaves `Color32::PLACEHOLDER`, which does not
resolve `override_text_color`.

`common::highlight_job(text, search, text_color, match_bg, match_fg)`
requires the caller to pass `ui.visuals().text_color()` explicitly.

## 10. Themes

`Theme` is the built-in palette enum. It exposes:

- `Theme::SYSTEM`, `Theme::DARK`, `Theme::LIGHT` for theme pickers.
- `label()` for display text.
- `config_value()` / `from_config()` for persistence.
- `palette(system_dark)` for the resolved `ThemePalette`.
- `apply(ctx, theme, system_dark)` to install the palette.

Shipped: 19 themes.

- `Fusion` is the fixed light default, independent of the OS. It ignores
  `system_dark`.
- `Native` ("OS Default") probes the platform palette through
  `egui_native_look`, falling back to Fusion light/dark on Wine or an
  unsupported backend. The probe is cached briefly and keyed on
  `system_dark`, so a live OS light/dark flip still takes effect.
- 11 dark and 6 light themes fill the `DARK` / `LIGHT` groups.

## 11. Adding a theme

1. Add the `Theme` variant in `src/theme/mod.rs`.
2. Add arms to `label()`, `config_value()`, `from_config()`, and
   `palette()`.
3. Add a palette function in `src/theme/palettes.rs` with the full field
   set and `dark`.
4. Add the variant to `SYSTEM`, `DARK`, or `LIGHT`, alphabetically by
   label.
5. Run the palette tests. Add a focused test if the palette breaks an
   assumption.

Contrast rules:

- `text` vs `bg`, `panel`, `button`, `button_hover`, `selection`,
  `selection_bg`, `stripe`, and `row_bg`: WCAG AA.
- `selection_bg` must be visibly distinct from `row_bg` and `stripe`.
- `bg` vs `panel` and `bg` vs `button`: visibly distinct.
- Light themes: `bg` darker than `panel`. Dark themes: `bg` darker than
  `panel`.

`src/theme/mod.rs` tests check every tested palette surface against
the contrast target, distinct row/selection colors, Fusion ignoring
`system_dark`, and group order. Keep them green.

## 12. Fonts

`setup_fonts(ctx, choice)` accepts:

- `"embedded"` - bundled Inter body font, registered as `embedded`.
- `"system"` - OS UI font, falling back to embedded Inter if none is
  found.
- anything else - keep egui's built-in Ubuntu-Light.

System font candidates:

- Windows: `C:\Windows\Fonts\segoeui.ttf`.
- macOS: `SFNS.ttf`, then `Arial.ttf`.
- Linux: DejaVu Sans, then Liberation Sans.

Bold is registered unconditionally as the named family `"Bold"`, backed
by `assets/Inter-Bold.ttf`, so `theme::bold(size)` works in every mode.
Body text is `assets/Inter.ttf`.

Fonts are embedded with `FontData::from_static(include_bytes!(...))`.
The Inter license is in `assets/Inter-LICENSE.txt`.

## 13. Icons

Icons come from `egui_lucide::Lucide`:

- `icons::button_icon(glyph, size)` uses `icons::STROKE`.
- `icons::button_icon_stroke(glyph, size, stroke)` overrides it.
- `icons::set_icon_color(color)` sets the tint.

The tint is thread-local and defaults to white. Set it from the UI thread
before building icons; the gallery sets it from the resolved palette each
frame. Icons are SVG, so `install_image_loaders` must have run.
