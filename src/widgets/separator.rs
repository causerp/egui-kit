//! Separator wrapper. Forwards to `egui::Ui::separator` today.
//! Win32 target: no tab stop, no focus behavior (docs/widgets.md).

use crate::widgets::common::assert_leaf_context;
use egui::Ui;

pub fn separator(ui: &mut Ui) -> egui::Response {
    assert_leaf_context(ui);
    ui.separator()
}
