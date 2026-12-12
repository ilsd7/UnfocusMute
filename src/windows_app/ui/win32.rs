mod accessibility;
mod control_factory;
mod control_geometry;
mod control_paint;
mod gdi;
mod hover;
mod icons;
mod list_items;
mod native_text;
mod navigation;
mod window;
mod window_class;

pub(super) use crate::wide::{path_to_wide, to_wide};
pub(super) use accessibility::{
    AccessibleText, accessibility_properties, clear_accessible_text, set_accessible_name,
};
#[cfg(test)]
pub(super) use control_factory::TestWindow;
pub(super) use control_factory::{ChildClass, ControlParent};
pub(super) use control_geometry::{
    center_control_vertically, centered_single_line_edit_rect, control_rect_in_parent,
    move_logical, set_region, window_frame_size, window_size_for_client_area,
};
pub(super) use control_paint::{
    ButtonState, control_background, control_paint_message, defer_reentrant_owner_draw,
    draw_flat_button, draw_icon_button_on, draw_input_frame, keyboard_focus, static_label_color,
    themed_control_color,
};
pub(super) use gdi::{
    DeviceContext, SelectedGdiObject, TextMeasure, font_text_height, measure_menu_text,
    measure_padded_text_width_px, measure_selected_text, measure_text_width, set_transparent_text,
    text_metrics, with_paint, with_saved_dc,
};
pub(super) use icons::WindowResources;
pub(super) use list_items::{NativeItems, list_item_at, list_item_rect};
pub(super) use native_text::{
    copy_wide_fixed, rtl_text_format, set_edit_caret_to_end, set_rtl_reading, set_text,
    storage_bytes_hint, text_reads_rtl, window_text_eq, window_text_into, window_text_len,
    with_native_text, with_utf16, with_wide_text, with_window_text,
};

pub(super) use hover::{
    control_is_hovered, hover_feedback_proc, install_hover_feedback, set_flat_button_full_height,
    set_hand_cursor_if_enabled, track_mouse_leave,
};
pub(super) use navigation::{
    default_button_message_result, dispatch_dialog_message, dispatch_message, ime_handles_key,
    plain_key,
};
pub(super) use window::{
    Command, attach_subclass, bind_window_data, clear_window_data, client_rect, enable_control,
    focus, get_message, hiword, invalidate_control, is_checked, loword, place_control_on_top, post,
    post_command, redraw, redraw_children, redraw_frame_on_focus_change, send, set_checkbox,
    set_font, show_control, system_command_closes_or_minimizes, window_data, window_rect,
};
pub(super) use window_class::WindowClass;

#[cfg(test)]
pub(super) use window::{reset_test_keyboard, test_message};
