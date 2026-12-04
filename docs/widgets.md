# Widget contract

Every interactive control in the kit lives in `src/widgets/`. The gallery
in `../examples/gallery.rs` exercises all of them and is the reference
usage.

## 1. Contract

- Public API matches egui 1:1 for the default path.
- Namespace swap is the only required call-site change:
  `egui::Foo` -> `widgets::Foo`, `ui.foo(...)` -> `widgets::foo(ui, ...)`.
- Win32 behavior fixes live inside the wrapper. Call sites do not change
  when a control's behavior changes.
- No new required parameters. New options are builder methods or
  opts-struct fields with a `Default`.
- A control's `Widget` implementation respects `ui.is_enabled()`, so
  `Ui::add_enabled` / `Ui::add_sized` compose without extra wrapping.
- Painted colors come from the palette, not literals. See [theme.md](theme.md).
- Bold text uses `theme::bold(size)`, not `.strong()`. See [theme.md](theme.md).
- Add widgets as leaves: do not wrap another interactive control around
  their response.

Host applications should route interactive controls through
`widgets::*` rather than calling `egui::*` directly. The wrappers own the
Win32 focus and keyboard behavior; bypassing them loses it.

## 2. Patterns

Each leaf control ships:

- A struct implementing `egui::Widget` when egui exposes the same control
  as a struct (`Label`, `Button`, `Checkbox`, `TextEdit`, `DragValue`,
  `Slider`, `ComboBox`).
- A free function for the `ui.foo(...)` form.
- Only a free function when egui has no struct for the control
  (`Spinner`, `Separator`, `selectable_label`, `radio_value`).

```rust
ui.add_enabled(can_reset, widgets::Button::new("Reset"));
widgets::button(ui, "Reset");
```

## 3. Keyboard and focus

The wrappers deliberately override parts of egui's focus model:

- Focus follows **pointer-down**, not a successful click release.
  Pressing a button and releasing outside does not activate it, but focus
  still moves.
- Arrow keys are locked to most focused controls (buttons, checkboxes,
  radios, selectable labels, text fields, chips; combos lock Up/Down) so
  egui's spatial focus navigation does not move focus away mid-edit.
- Custom-painted controls (the empty-text checkbox and the chip close
  box) treat **Enter** and **Space** as activation, consuming the key.
- Built-in egui controls keep egui's activation behavior (for example,
  Space toggles a checkbox with text).
- Labels, separators, and spinners are not tab stops.
- The forwarded widgets (`Slider`, `DragValue`, `spinner`, `separator`)
  keep egui's default behavior; `Label` is explicitly non-focusable.

`lock_arrows` uses `Memory::set_focus_lock_filter`. The filter must be set
during rendering because egui's focus-navigation pass runs before widget
code. Consuming the key later is too late. See [egui-0.37.md](egui-0.37.md).

## 4. Inventory

### Leaf controls

| Control | Struct | Free function |
|---|---|---|
| Label | `Label` | `label(ui, text)` |
| Button | `Button` | `button(ui, text)`, `small_button(ui, text)` |
| Checkbox | `Checkbox` | `checkbox(ui, &mut bool, text)` |
| Separator | - | `separator(ui)` |
| Spinner | - | `spinner(ui)` |
| Selectable label | - | `selectable_label(ui, bool, text)` |
| Selectable value | - | `selectable_value(ui, &mut T, T, text)` |
| Radio button | - | `radio_value(ui, &mut T, T, text)` |
| TextEdit Enter commit | - | `text_edit_enter_committed(ui, response)` |

### Composite controls

| Control | API |
|---|---|
| ComboBox | `ComboBox` with dual `show_ui` / `items().show()` APIs; `select_combo` helper |
| TextEdit | `TextEdit` |
| DragValue | `DragValue` |
| Slider | `Slider` |
| SelectableTable | `SelectableTable` |
| CheckboxRow | `CheckboxRow`, `checkbox_row` |
| LabeledRow | `LabeledRow`, `labeled_row` |
| Chip | `render_chip` |
| Numeric preset field | `editable_combo` |
| String preset field | `string_combo` |

## 5. Buttons and dialog rows

`Button` forwards to `egui::Button` and adds pointer-down focus,
arrow-key locking, and a focus rectangle. Builder methods: `new`,
`image_and_text`, `image`, `selected`, `min_size`, `small`, `frame`,
`shortcut_text`.

Custom-painted controls return `ActivatedResponse` instead of
`egui::Response`, because egui does not allow a widget to set
`Response::clicked()` from outside. `ActivatedResponse` reports
`clicked()`, `changed()`, and `activated()`, forwards hover text, and
dereferences to the underlying response.

Focus helpers:

- `focus_on_pointer_down(ui, &response)` moves focus on primary press.
- `paint_focus_box(ui, rect, corner_radius)` draws the inset focus ring.
- `activate_focused_on_keyboard(ui, &response)` consumes Enter/Space.
- `lock_arrows(ui, response.id)` installs the arrow-key focus filter.

Dialog action rows follow Win32 placement: primary action left, Cancel
right, group right-aligned at the dialog's bottom-right.

- `button_min_width(ui, text)` measures the minimum button width.
- `right_aligned_button_row(ui, labels)` measures the row, inserts the
  leading spacer, then adds buttons in registration order.
  Registration order = visual order = tab order = argument order.
- `right_aligned_group(ui, content_w, add_widgets)` is the custom-content
  form.

`right_aligned_button_row` needs a stable `ui.available_width()`. Call
`ui.set_width(...)` before the row. Do not implement this with
`Layout::right_to_left`: egui registers focus in code order, so Cancel
would take focus before the default button. Do not use
`Layout::left_to_right(...).with_main_align(Align::RIGHT)` either; the
child gets a content-sized rect and has no slack to align into.

## 6. Toggles and rows

- `Checkbox` paints its own box when text is empty, so `inset_right`
  places the box exactly. With text it forwards to `egui::Checkbox`.
  Both paths add pointer-down focus and arrow locking.
- `CheckboxRow` makes the whole row clickable while keeping one tab stop
  on the checkbox. `search` dims non-matching rows and highlights the
  matching label text; `enabled(false)` dims and disables. The focus ring
  surrounds the row.
- `LabeledRow` puts a left label and a right-aligned widget in one row.
  `search` highlights label matches and dims non-matching rows.
  `labeled_row(ui, label, widget)` is the function form.
- `selectable_label` / `selectable_value` / `radio_value` add
  pointer-down focus and arrow locking to their egui counterparts.
- `Label` forwards `wrap`, `wrap_mode`, `truncate`, `selectable`, and
  `sense`; it is not a tab stop by default.

## 7. Text and numbers

`TextEdit` forwards to `egui::TextEdit` with `singleline`, `multiline`,
`hint_text`, `desired_width`, `frame`, `margin`, and `align`, then locks
arrows so they move the caret instead of focus.

`text_edit_enter_committed(ui, response)` is true on an unmodified Enter
press while the field has, or just had, focus.

`DragValue` and `Slider` currently forward to egui. The intended Win32
behavior is Up/Down or Left/Right to step, Enter to commit, Escape to
revert. Do not rely on those semantics until they are implemented.

## 8. Combo boxes

`ComboBox` has two APIs:

- `.show_ui(ui, |ui| { ... })` is a thin forward to egui's combo. The
  caller renders rows; stock behavior.
- `.items(&items).show(ui) -> Option<String>` is the enhanced form. The
  widget owns the rows, highlight, hover suppression, auto-commit, and
  refocus.

Builder methods: `new`, `from_id_salt`, `from_label`, `width`, `height`,
`selected_text`, `wrap`, `truncate`, `close_behavior`, `items`,
`current`, `popup_width`, `auto_commit`, `popup_tooltip`, `style`,
`request_focus`, `max_items`.

`ComboItem` variants: `Item`, `Separator`, `Header`. Constructors:
`item(value, label)`, `item_with_tooltip(value, label, tooltip)`,
`header(label)`.

Behavior of the enhanced form:

- The trigger needs a stable `id_salt`; it is part of the persistent id.
- **Arrow Down / Arrow Up** step through items when the combo is closed
  and return the new value. While the popup is open they move the
  highlight.
- **Enter** commits the highlight when `auto_commit` is off; with
  `auto_commit`, moving the highlight commits immediately.
- **Escape** closes the popup and returns focus to the trigger. **Tab**
  closes the popup and lets focus leave.
- The popup is the same width as the trigger unless `popup_width` is set.
  The inner width subtracts `POPUP_FRAME_OVERHEAD`; long labels are
  end-ellipsized with a tooltip.
- The list caps at `max_items` (default `DEFAULT_MAX_ITEMS`) and scrolls
  beyond that. Hover reasserts the highlight only when the pointer moved
  this frame, so arrows are not fought by a stationary mouse.
- `select_combo(ui, id_salt, current, items, width, popup_width,
  auto_commit)` returns `Option<String>` and is the common shorthand.

## 9. Editable and string combos

`editable_combo` is a numeric field with an optional preset popup. It
matches the combo frame geometry.

```rust
pub fn editable_combo<T>(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut T,
    presets: &[T],
    suffix: &str,
    width: f32,
    popup_min_width: f32,
    format: impl Fn(&T) -> String,
    parse: impl Fn(&str) -> Option<T>,
    clamp: impl Fn(T) -> T,
    auto_commit: bool,
) -> Response
where
    T: Clone + PartialEq;
```

- Buffers text locally. Commit on Enter only.
- Blur without Enter reverts to the stored value.
- External value changes re-sync the buffer without stealing focus.
- Preset picks parse, clamp, and write back.
- Supply a `clamp`; typed input must never write an out-of-range value.
- `auto_commit` forwards to the popup behavior.
- `EDITABLE_COMBO_WIDTH` is the default width.

`string_combo(ui, id_salt, value, presets, width, auto_commit)` is the
string form. Presets are `(label, template)` pairs; picking one writes the
template.

Do not fork this widget for another numeric type. Extend the generic.

## 10. Selectable table

`SelectableTable::show(ui)` returns a `TableAction`; the caller owns
selection, sorting, and activation state.

Caller fields:

- `columns: &[ColumnSpec]`, `rows: &[T]`, `selected_index`,
  `sort: Option<(usize, bool)>`.
- `palette`, `row_height`, `header_height`, `cell_pad_left`.
- `keyboard_blocked`, `keyboard_skip_home_end`, `activate_on_space`.
- `tab_focus_target`, `tab_next_target`.
- `column_menu: Option<&dyn Fn(&mut Ui)>`.
- `render_row`.

`TableAction` variants: `None`, `Select(usize)`, `Activate(usize)`,
`Sort { column, ascending }`.

`ColumnSpec { label, kind }`; `ColumnKind::Fixed(width)` uses the width
verbatim, `ColumnKind::Flexible { min_width }` takes its minimum plus an
equal share of the remaining space. `compute_column_widths` is the single
width calculation.

Provided automatically:

- Click anywhere on a row selects; double-click activates.
- Arrow Up/Down move by one row.
- Home/End jump to first/last unless `keyboard_skip_home_end` is set.
- Page Up/Down move by the visible page.
- Enter activates the selected row; Space does too when
  `activate_on_space` is set.
- Instant scroll to the selected row and minimum scroll-into-view.
- Header painting as one rect, hover tint, separators, sort indicator.
- Tab/Shift+Tab leave through `tab_next_target` / `tab_focus_target`
  once the table owns focus.
- Header click returns `TableAction::Sort`; first click is ascending.
- The optional `column_menu` runs a context menu on every header cell.
  The caller funnels changes through a `RefCell` and applies them after
  `show` returns.

Set `keyboard_blocked` while a text field or search box owns the keyboard,
so typing does not move the table selection.

Implementation note: the current code also gates Enter/Space activation
behind `keyboard_skip_home_end`. Leave it false if the table must handle
Enter or Space.

Cell helpers:

- `ellipsize(painter, text, max_width, font, style)` with
  `EllipsizeStyle::Middle` (preserves a trailing tag) or
  `EllipsizeStyle::End`.
- `render_meta_cell` draws a secondary metadata cell with the same rules.
- Defaults: `DEFAULT_ROW_HEIGHT`, `DEFAULT_HEADER_HEIGHT`,
  `DEFAULT_CELL_PAD_LEFT`.

Caller styling:

- Put the table in `Frame::fill(palette.panel)` inside a `bg` panel.
- Cell text uses `palette.readable_text(palette.panel)`.
- Use `render_meta_cell` for metadata columns and `ellipsize` plus
  `painter.text` for primary names.
- Keep striping. The widget paints the header background, separators,
  hover tint, and sort indicator.

Do not patch around `SelectableTable` for one feature. Extend the widget.

## 11. Layout and misc

- `separator(ui)` and `spinner(ui)` are non-focusable leaf widgets.
- `render_chip(ui, text)` draws a removable chip with a close box. The
  width floors at two monospace characters so short labels align. The
  close box returns `ActivatedResponse` and accepts Enter/Space.

## 12. Directory

```
src/widgets/
├── mod.rs
├── common.rs              highlight_job, shared helpers
├── label.rs
├── button.rs
├── checkbox.rs
├── checkbox_row.rs
├── labeled_row.rs
├── selectable.rs
├── radio.rs
├── text_edit.rs
├── drag_value.rs
├── slider.rs
├── spinner.rs
├── separator.rs
├── chip.rs
├── combo/
│   ├── mod.rs
│   ├── frame.rs
│   ├── popup.rs
│   └── editable.rs
└── selectable_table/
    ├── mod.rs
    ├── columns.rs
    ├── ellipsize.rs
    └── keyboard.rs
```

One file per control. Shared helpers live in `common.rs`.

## 13. Not wrapped

Layout containers: `Panel`, `CentralPanel`, `Window`, `Modal`, `Area`,
`Grid`, `MenuBar`, `Popup`, `ScrollArea`. Wrap on demand if a Win32 fix
applies.

`Ui` drawing and layout helpers stay on `Ui`.

## 14. Behavior status

- **Done.** Checkbox click-focus and row-wide focus ring.
- **Done.** TextEdit Enter-commit helper.
- **Done.** Enhanced ComboBox keyboard, popup, and refocus paths.
- **Done.** SelectableTable keyboard, header sort, and scroll behavior.
- **Done.** Theme palettes, contrast helpers, fonts, and icons.
- **Verify-only.** Closed-popup refocus paths after an egui bump.
- **Deferred.** DragValue arrow-key semantics.
- **Deferred.** Slider Left/Right step, Enter commit, Escape revert.
- **Deferred.** RadioButton arrow-key switching inside a group.
- **No-op for now.** `Button::small()` and `small_button` render a normal
  button; the size variant is not implemented.
- **Out of scope.** Tab bar and other app chrome; they are not leaf
  controls.

## 15. Forbidden

- Do not add an application dependency to `egui-kit`.
- Do not add Win32 behavior at a call site. It goes in the wrapper.
- Do not fork an existing wrapper for a one-off. Extend it.
- Do not change a wrapper's public API without checking section 1.
- Do not add color literals to widget code.
- Do not use `.strong()` for bold.
- Do not call `egui::Foo` from host UI code when `widgets::Foo` exists.
- Do not hand-roll table keyboard, header, or scroll-to-row behavior.

## 16. Adding a widget

1. Add `src/widgets/<name>.rs` with a struct implementing `egui::Widget`
   and, where egui has one, a free function for the `ui.foo(...)` form.
2. Re-export both from `src/widgets/mod.rs`.
3. Add a section to `examples/gallery.rs` that exercises every option.
4. Keep the public API compatible with egui's default path; add new
   options as builder methods, not required parameters.
5. Put Win32 behavior fixes in the widget, never at the call site.
6. Use `theme::bold` for bold text and palette colors for paint.
7. Update this file and [development.md](development.md) if the edit-site map
   changes.
