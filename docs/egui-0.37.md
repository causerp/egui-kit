# egui 0.37 quirks

The kit is pinned to egui 0.37. Re-verify every item here on an egui bump.
Code is the truth; update this file when behavior changes.

## 1. Focus and input

- **Set the focus lock filter during rendering.**
  `ui.memory_mut(|m| m.set_focus_lock_filter(id, EventFilter { ... }))`
  must run in the widget's render path. egui's focus-navigation pass runs
  before widget code, so consuming the arrow key later is too late.
  See `widgets/button.rs::lock_arrows` and `widgets/combo/mod.rs`.

- **Focus follows pointer-down, not click.**
  `Response::clicked()` is post-release. Call
  `focus_on_pointer_down` from `is_pointer_button_down_on()` when the
  primary button is down. Releasing outside must not activate, but focus
  stays.

- **A widget cannot set `Response::clicked()`.**
  Custom-painted controls return `ActivatedResponse`, which combines the
  underlying response with an `activated` flag. Do not fake activation by
  mutating state outside the response.

- **Use stable persistent IDs.**
  Combos build `ui.make_persistent_id(("combo_trigger", id_salt))`.
  Auto IDs drift when allocation counts around the widget change, which
  breaks `has_focus()` and `had_focus_last_frame()`. Never use
  `egui::Id::new(("ns", idx))`; use `ui.scope_id().with(("ns", idx))`.

- **`has_focus` and `had_focus_last_frame` differ.**
  Enter-commit helpers accept either, because egui may move focus earlier
  in the frame than the widget renders.

## 2. Popups and combos

- **`Popup::menu` frame overhead.**
  `set_width(width)` produces a total width of `width + overhead`.
  `POPUP_FRAME_OVERHEAD` is subtracted when setting the inner content
  width. Do not hardcode a different number.

- **Hover must not fight the keyboard.**
  The combo reasserts the hovered highlight only when the pointer moved
  this frame (`last_pointer`). Otherwise a stationary mouse would undo
  every arrow-key move.

- **Close behavior is explicit.**
  `ComboBox::close_behavior` applies to the forwarded `show_ui` path. The
  enhanced popup always uses close-on-click-outside, plus Enter, Escape,
  and Tab handling, and refocuses the trigger when appropriate.

## 3. Tables

- **Click sense on the table, not the cells.**
  Use `.sense(Sense::CLICK)` on `TableBuilder` and read
  `row.response()`. Per-cell `Sense::click()` has colliding auto-IDs.
  Cells use `Sense::hover()`.

- **Disable animated scrolling.**
  `style.animation_time = 0` does not disable `ScrollArea` animation.
  Use `.animate_scrolling(false)` on `TableBuilder`.

- **Minimum scroll, not center.**
  `scroll_to_row(idx, None)` scrolls minimally. `Some(Center)` always
  centers the row.

- **Header background is one rect.**
  Paint one rect spanning the full width, extended 8 px below the header
  height so the gap to the first row is covered. Do not paint per cell.

- **Striping is intentional.**
  Keep `.striped(true)`; removing it collapses the row separation.
  The stripe color comes from `faint_bg_color` (`palette.stripe`).

## 4. Styling

- **Set both theme slots.**
  `ctx.set_visuals()` writes only the slot matching `visuals.dark_mode`.
  Use `ctx.set_visuals_of(Light, ...)` and `(Dark, ...)`; see
  `theme::apply`.

- **`ctx.style()` is gone.**
  Use `ctx.style_of(theme)` outside a widget. Inside a widget,
  `ui.style()` / `ui.style_mut()` are subtree-scoped;
  `ctx.all_styles_mut(...)` is app-wide.

- **`Color32::PLACEHOLDER` is not resolved.**
  Every `TextFormat` in a `LayoutJob` needs an explicit color, otherwise
  it does not follow `override_text_color`. `highlight_job` takes the
  text color as a parameter.

- **`.strong()` is a color shift.**
  It resolves to `override_text_color`, so it is a no-op under this
  theme. Use `theme::bold(size)`.

- **`selectable_label` sizes to its text.**
  It cannot fill a fixed nav row. `Button::frame(false)` also loses the
  hover/selected fill. Paint custom nav rows manually if needed.

- **`Response::hovered()` is false under a child.**
  Use `contains_pointer()` for row hover when interactive children sit on
  top. The table and checkbox row already do.

## 5. Layout

- **`ui.put` shifts the parent cursor.**
  Use `ui.new_child(UiBuilder::new().max_rect(...))` for an embedded
  field. The editable combo does this for its frameless TextEdit.

- **`ui.allocate_exact_size` + `ui.interact` for custom controls.**
  Allocate the rect, then interact with a stable ID. Do not advance the
  layout cursor twice.

- **`ui.set_opacity` and `ui.disable` are scoped.**
  Use `ui.scope` to dim/disable a row without leaking state.
  `CheckboxRow` uses this for search misses and disabled rows.

## 6. Upgrade checklist

When bumping egui:

1. Update `Cargo.toml` and the README MSRV line.
2. Re-check every item above against the new version.
3. Re-run the gallery and the table/combo keyboard paths.
4. Re-run palette contrast tests.
5. Update this file, or delete resolved items.
