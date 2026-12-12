#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod capture;
mod i18n;
mod input;
mod win32;

use app::{handle_message, notify_zone_selected, AppWindow};
use std::mem;

unsafe extern "system" fn window_proc(
    hwnd: win32::Hwnd,
    message: u32,
    wparam: win32::Wparam,
    lparam: win32::Lparam,
) -> win32::Lresult {
    if message == win32::WM_CREATE {
        win32::set_timer(hwnd, 1, 50, std::ptr::null_mut());
        return 0;
    }
    if message == win32::WM_APP_ZONE_SELECTED && wparam == 0 {
        notify_zone_selected();
        return 0;
    }
    if message == win32::WM_CLOSE {
        if let Some(app) = app::state_mut() {
            app.save_file();
        }
        win32::destroy_window(hwnd);
        return 0;
    }
    if message == win32::WM_DESTROY {
        win32::kill_timer(hwnd, 1);
        win32::post_quit_message(0);
        return 0;
    }
    if let Some(result) = handle_message(hwnd, message, wparam, lparam) {
        return result;
    }
    win32::def_window_proc_w(hwnd, message, wparam, lparam)
}

fn main() {
    unsafe {
        win32::set_process_dpi_aware();
        let instance = win32::get_module_handle_w(std::ptr::null());
        let class_name = win32::wide("AutoFishNativeMain");
        let cursor = win32::load_cursor_w(std::ptr::null_mut(), win32::IDC_ARROW as *const u16);
        let app_icon = win32::load_image_w(
            instance,
            win32::int_resource(1),
            win32::IMAGE_ICON,
            32,
            32,
            0,
        );
        let class = win32::WndClassW {
            style: win32::CS_HREDRAW | win32::CS_VREDRAW,
            wnd_proc: Some(window_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: app_icon,
            cursor,
            background: std::ptr::null_mut(),
            menu_name: std::ptr::null(),
            class_name: class_name.as_ptr(),
        };
        if win32::register_class_w(&class) == 0 {
            return;
        }

        let mut app_window = AppWindow::new();
        let title = win32::wide(&app_window.title());
        let hwnd = win32::create_window_ex_w(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            win32::WS_OVERLAPPED | win32::WS_CAPTION | win32::WS_SYSMENU | win32::WS_MINIMIZEBOX,
            120,
            60,
            app_window.width(),
            app_window.height(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        let icon_big = win32::load_image_w(
            instance,
            win32::int_resource(1),
            win32::IMAGE_ICON,
            32,
            32,
            0,
        );
        let icon_small = win32::load_image_w(
            instance,
            win32::int_resource(1),
            win32::IMAGE_ICON,
            16,
            16,
            0,
        );
        win32::send_message_w(
            hwnd,
            win32::WM_SETICON,
            win32::ICON_BIG,
            icon_big as win32::Lparam,
        );
        win32::send_message_w(
            hwnd,
            win32::WM_SETICON,
            win32::ICON_SMALL,
            icon_small as win32::Lparam,
        );
        let dark_mode: u32 = 1;
        let caption_color = win32::rgb(28, 27, 31);
        let text_color = win32::rgb(230, 225, 229);
        win32::dwm_set_window_attribute(
            hwnd,
            20,
            (&dark_mode as *const u32).cast(),
            std::mem::size_of_val(&dark_mode) as u32,
        );
        win32::dwm_set_window_attribute(
            hwnd,
            35,
            (&caption_color as *const u32).cast(),
            std::mem::size_of_val(&caption_color) as u32,
        );
        win32::dwm_set_window_attribute(
            hwnd,
            36,
            (&text_color as *const u32).cast(),
            std::mem::size_of_val(&text_color) as u32,
        );
        win32::show_window(hwnd, win32::SW_SHOW);
        win32::update_window(hwnd);

        let mut message = mem::zeroed::<win32::Msg>();
        while win32::get_message_w(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
            win32::translate_message(&message);
            win32::dispatch_message_w(&message);
        }
        app_window.drop_state();
    }
}
