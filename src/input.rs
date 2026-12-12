use crate::win32::{
    self, Input, InputUnion, KeyboardInput, MouseInput, INPUT_KEYBOARD, INPUT_MOUSE,
    KEYEVENTF_KEYUP, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK,
};
use std::mem::size_of;

pub fn press_key(virtual_key: u32) {
    toggle_key(virtual_key, true);
    toggle_key(virtual_key, false);
}

pub fn toggle_key(virtual_key: u32, pressed: bool) {
    let key_down = key_input(virtual_key as u16, 0);
    let key_up = key_input(virtual_key as u16, KEYEVENTF_KEYUP);
    unsafe {
        let event = if pressed { &key_down } else { &key_up };
        win32::send_input(1, event, size_of::<Input>() as i32);
    }
}

pub fn right_click_at(x: i32, y: i32, shift: bool) {
    unsafe {
        if shift {
            toggle_key(win32::VK_SHIFT, true);
        }
        let virtual_x = win32::get_system_metrics(win32::SM_XVIRTUALSCREEN);
        let virtual_y = win32::get_system_metrics(win32::SM_YVIRTUALSCREEN);
        let virtual_width = win32::get_system_metrics(win32::SM_CXVIRTUALSCREEN).max(2);
        let virtual_height = win32::get_system_metrics(win32::SM_CYVIRTUALSCREEN).max(2);
        let normalized_x = ((x - virtual_x) * 65_535 / (virtual_width - 1)).clamp(0, 65_535);
        let normalized_y = ((y - virtual_y) * 65_535 / (virtual_height - 1)).clamp(0, 65_535);
        let inputs = [
            mouse_input(
                normalized_x,
                normalized_y,
                MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
            ),
            mouse_input(0, 0, MOUSEEVENTF_RIGHTDOWN),
            mouse_input(0, 0, MOUSEEVENTF_RIGHTUP),
        ];
        win32::send_input(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<Input>() as i32,
        );
        if shift {
            toggle_key(win32::VK_SHIFT, false);
        }
    }
}

fn key_input(virtual_key: u16, flags: u32) -> Input {
    Input {
        input_type: INPUT_KEYBOARD,
        data: InputUnion {
            keyboard: KeyboardInput {
                virtual_key,
                scan_code: 0,
                flags,
                time: 0,
                extra_info: 0,
            },
        },
    }
}

fn mouse_input(dx: i32, dy: i32, flags: u32) -> Input {
    Input {
        input_type: INPUT_MOUSE,
        data: InputUnion {
            mouse: MouseInput {
                dx,
                dy,
                mouse_data: 0,
                flags,
                time: 0,
                extra_info: 0,
            },
        },
    }
}
