#![allow(dead_code)]

use std::ffi::c_void;
use std::ptr;

pub type Hwnd = *mut c_void;
pub type Hinstance = *mut c_void;
pub type Hicon = *mut c_void;
pub type Hcursor = *mut c_void;
pub type Hbrush = *mut c_void;
pub type Hpen = *mut c_void;
pub type Hfont = *mut c_void;
pub type Hdc = *mut c_void;
pub type Hbitmap = *mut c_void;
pub type Hgdiobj = *mut c_void;
pub type Lresult = isize;
pub type Wparam = usize;
pub type Lparam = isize;
pub type Lpvoid = *mut c_void;
pub type Handle = *mut c_void;

pub const WM_NCCREATE: u32 = 0x0081;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_PAINT: u32 = 0x000f;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_MOUSEWHEEL: u32 = 0x020a;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_APP_ZONE_SELECTED: u32 = 0x8001;
pub const ICON_SMALL: usize = 0;
pub const ICON_BIG: usize = 1;
pub const IMAGE_ICON: u32 = 1;
pub const DI_NORMAL: u32 = 0x0003;

pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_CAPTION: u32 = 0x00c0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;

pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;
pub const SW_SHOW: i32 = 5;
pub const SW_RESTORE: i32 = 9;
pub const SW_HIDE: i32 = 0;
pub const LWA_ALPHA: u32 = 0x0000_0002;
pub const IDC_ARROW: usize = 32512;
pub const IDC_CROSS: usize = 32515;
pub const SM_CXSCREEN: i32 = 0;
pub const SM_CYSCREEN: i32 = 1;
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;

pub const DT_LEFT: u32 = 0x0000;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_RIGHT: u32 = 0x0002;
pub const DT_TOP: u32 = 0x0000;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_WORDBREAK: u32 = 0x0010;
pub const DT_END_ELLIPSIS: u32 = 0x8000;
pub const TRANSPARENT: i32 = 1;
pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD: i32 = 700;

pub const SRCCOPY: u32 = 0x00cc_0020;
pub const DIB_RGB_COLORS: u32 = 0;
pub const BI_RGB: u32 = 0;
pub const INPUT_MOUSE: u32 = 0;
pub const INPUT_KEYBOARD: u32 = 1;
pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const MOUSEEVENTF_MOVE: u32 = 0x0001;
pub const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
pub const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
pub const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
pub const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
pub const MOUSEEVENTF_VIRTUALDESK: u32 = 0x4000;
pub const MOUSEEVENTF_ABSOLUTE: u32 = 0x8000;
pub const VK_ESCAPE: u32 = 0x1b;
pub const VK_F2: u32 = 0x71;
pub const VK_SHIFT: u32 = 0x10;
pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[repr(C)]
pub struct PaintStruct {
    pub hdc: Hdc,
    pub f_erase: i32,
    pub rc_paint: Rect,
    pub f_restore: i32,
    pub f_inc_update: i32,
    pub rgb_reserved: [u8; 32],
}

#[repr(C)]
pub struct Msg {
    pub hwnd: Hwnd,
    pub message: u32,
    pub w_param: Wparam,
    pub l_param: Lparam,
    pub time: u32,
    pub point: Point,
}

#[repr(C)]
pub struct WndClassW {
    pub style: u32,
    pub wnd_proc: Option<unsafe extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult>,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: Hinstance,
    pub icon: Hicon,
    pub cursor: Hcursor,
    pub background: Hbrush,
    pub menu_name: *const u16,
    pub class_name: *const u16,
}

#[repr(C)]
pub struct BitmapInfoHeader {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: u32,
    pub size_image: u32,
    pub x_pels_per_meter: i32,
    pub y_pels_per_meter: i32,
    pub clr_used: u32,
    pub clr_important: u32,
}

#[repr(C)]
pub struct BitmapInfo {
    pub header: BitmapInfoHeader,
    pub colors: [u32; 1],
}

#[repr(C)]
pub union InputUnion {
    pub mouse: MouseInput,
    pub keyboard: KeyboardInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MouseInput {
    pub dx: i32,
    pub dy: i32,
    pub mouse_data: u32,
    pub flags: u32,
    pub time: u32,
    pub extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyboardInput {
    pub virtual_key: u16,
    pub scan_code: u16,
    pub flags: u32,
    pub time: u32,
    pub extra_info: usize,
}

#[repr(C)]
pub struct Input {
    pub input_type: u32,
    pub data: InputUnion,
}

#[link(name = "user32")]
unsafe extern "system" {
    #[link_name = "CreateWindowExW"]
    pub fn create_window_ex_w(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: *mut c_void,
        instance: Hinstance,
        param: Lpvoid,
    ) -> Hwnd;
    #[link_name = "RegisterClassW"]
    pub fn register_class_w(class: *const WndClassW) -> u16;
    #[link_name = "DefWindowProcW"]
    pub fn def_window_proc_w(hwnd: Hwnd, message: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
    #[link_name = "DestroyWindow"]
    pub fn destroy_window(hwnd: Hwnd) -> i32;
    #[link_name = "ShowWindow"]
    pub fn show_window(hwnd: Hwnd, command: i32) -> i32;
    #[link_name = "UpdateWindow"]
    pub fn update_window(hwnd: Hwnd) -> i32;
    #[link_name = "GetMessageW"]
    pub fn get_message_w(message: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    #[link_name = "TranslateMessage"]
    pub fn translate_message(message: *const Msg) -> i32;
    #[link_name = "DispatchMessageW"]
    pub fn dispatch_message_w(message: *const Msg) -> Lresult;
    #[link_name = "PostQuitMessage"]
    pub fn post_quit_message(exit_code: i32);
    #[link_name = "LoadCursorW"]
    pub fn load_cursor_w(instance: Hinstance, cursor_name: *const u16) -> Hcursor;
    #[link_name = "LoadImageW"]
    pub fn load_image_w(
        instance: Hinstance,
        name: *const u16,
        image_type: u32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> Handle;
    #[link_name = "SendMessageW"]
    pub fn send_message_w(hwnd: Hwnd, message: u32, wparam: Wparam, lparam: Lparam) -> Lresult;
    #[link_name = "DrawIconEx"]
    pub fn draw_icon_ex(
        hdc: Hdc,
        x: i32,
        y: i32,
        icon: Hicon,
        width: i32,
        height: i32,
        step: u32,
        brush: Hbrush,
        flags: u32,
    ) -> i32;
    #[link_name = "SetCursor"]
    pub fn set_cursor(cursor: Hcursor) -> Hcursor;
    #[link_name = "SetTimer"]
    pub fn set_timer(hwnd: Hwnd, timer_id: usize, interval: u32, callback: *mut c_void) -> usize;
    #[link_name = "KillTimer"]
    pub fn kill_timer(hwnd: Hwnd, timer_id: usize) -> i32;
    #[link_name = "InvalidateRect"]
    pub fn invalidate_rect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    #[link_name = "GetClientRect"]
    pub fn get_client_rect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    #[link_name = "BeginPaint"]
    pub fn begin_paint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    #[link_name = "EndPaint"]
    pub fn end_paint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
    #[link_name = "SetCapture"]
    pub fn set_capture(hwnd: Hwnd) -> Hwnd;
    #[link_name = "ReleaseCapture"]
    pub fn release_capture() -> i32;
    #[link_name = "SetFocus"]
    pub fn set_focus(hwnd: Hwnd) -> Hwnd;
    #[link_name = "SetForegroundWindow"]
    pub fn set_foreground_window(hwnd: Hwnd) -> i32;
    #[link_name = "GetForegroundWindow"]
    pub fn get_foreground_window() -> Hwnd;
    #[link_name = "BringWindowToTop"]
    pub fn bring_window_to_top(hwnd: Hwnd) -> i32;
    #[link_name = "AttachThreadInput"]
    pub fn attach_thread_input(attach: u32, attach_to: u32, attach_input: i32) -> i32;
    #[link_name = "IsIconic"]
    pub fn is_iconic(hwnd: Hwnd) -> i32;
    #[link_name = "ClientToScreen"]
    pub fn client_to_screen(hwnd: Hwnd, point: *mut Point) -> i32;
    #[link_name = "SetCursorPos"]
    pub fn set_cursor_pos(x: i32, y: i32) -> i32;
    #[link_name = "SendInput"]
    pub fn send_input(count: u32, inputs: *const Input, size: i32) -> u32;
    #[link_name = "RegisterHotKey"]
    pub fn register_hot_key(hwnd: Hwnd, id: i32, modifiers: u32, key: u32) -> i32;
    #[link_name = "UnregisterHotKey"]
    pub fn unregister_hot_key(hwnd: Hwnd, id: i32) -> i32;
    #[link_name = "SetLayeredWindowAttributes"]
    pub fn set_layered_window_attributes(hwnd: Hwnd, color_key: u32, alpha: u8, flags: u32) -> i32;
    #[link_name = "GetDC"]
    pub fn get_dc(hwnd: Hwnd) -> Hdc;
    #[link_name = "ReleaseDC"]
    pub fn release_dc(hwnd: Hwnd, hdc: Hdc) -> i32;
    #[link_name = "GetSystemMetrics"]
    pub fn get_system_metrics(index: i32) -> i32;
    #[link_name = "SetProcessDPIAware"]
    pub fn set_process_dpi_aware() -> i32;
    #[link_name = "EnumWindows"]
    pub fn enum_windows(
        callback: Option<unsafe extern "system" fn(Hwnd, Lparam) -> i32>,
        lparam: Lparam,
    ) -> i32;
    #[link_name = "IsWindow"]
    pub fn is_window(hwnd: Hwnd) -> i32;
    #[link_name = "IsWindowVisible"]
    pub fn is_window_visible(hwnd: Hwnd) -> i32;
    #[link_name = "GetWindowTextLengthW"]
    pub fn get_window_text_length_w(hwnd: Hwnd) -> i32;
    #[link_name = "GetWindowTextW"]
    pub fn get_window_text_w(hwnd: Hwnd, text: *mut u16, max_count: i32) -> i32;
    #[link_name = "GetWindowThreadProcessId"]
    pub fn get_window_thread_process_id(hwnd: Hwnd, process_id: *mut u32) -> u32;
    #[link_name = "GetWindowRect"]
    pub fn get_window_rect(hwnd: Hwnd, rect: *mut Rect) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    #[link_name = "CreateSolidBrush"]
    pub fn create_solid_brush(color: u32) -> Hbrush;
    #[link_name = "CreatePen"]
    pub fn create_pen(style: i32, width: i32, color: u32) -> Hpen;
    #[link_name = "SelectObject"]
    pub fn select_object(hdc: Hdc, object: Hgdiobj) -> Hgdiobj;
    #[link_name = "DeleteObject"]
    pub fn delete_object(object: Hgdiobj) -> i32;
    #[link_name = "FillRect"]
    pub fn fill_rect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    #[link_name = "RoundRect"]
    pub fn round_rect(
        hdc: Hdc,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> i32;
    #[link_name = "Rectangle"]
    pub fn rectangle(hdc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    #[link_name = "SetBkMode"]
    pub fn set_bk_mode(hdc: Hdc, mode: i32) -> i32;
    #[link_name = "SetTextColor"]
    pub fn set_text_color(hdc: Hdc, color: u32) -> u32;
    #[link_name = "CreateFontW"]
    pub fn create_font_w(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        char_set: u32,
        output_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: *const u16,
    ) -> Hfont;
    #[link_name = "DrawTextW"]
    pub fn draw_text_w(hdc: Hdc, text: *const u16, count: i32, rect: *mut Rect, format: u32)
        -> i32;
    #[link_name = "CreateCompatibleDC"]
    pub fn create_compatible_dc(hdc: Hdc) -> Hdc;
    #[link_name = "CreateCompatibleBitmap"]
    pub fn create_compatible_bitmap(hdc: Hdc, width: i32, height: i32) -> Hbitmap;
    #[link_name = "BitBlt"]
    pub fn bit_blt(
        dest: Hdc,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        source: Hdc,
        src_x: i32,
        src_y: i32,
        rop: u32,
    ) -> i32;
    #[link_name = "GetDIBits"]
    pub fn get_dibits(
        hdc: Hdc,
        bitmap: Hbitmap,
        start: u32,
        lines: u32,
        bits: Lpvoid,
        info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    #[link_name = "DeleteDC"]
    pub fn delete_dc(hdc: Hdc) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "GetModuleHandleW"]
    pub fn get_module_handle_w(name: *const u16) -> Hinstance;
    #[link_name = "GetCurrentProcessId"]
    pub fn get_current_process_id() -> u32;
    #[link_name = "GetCurrentThreadId"]
    pub fn get_current_thread_id() -> u32;
    #[link_name = "OpenProcess"]
    pub fn open_process(access: u32, inherit: i32, process_id: u32) -> Handle;
    #[link_name = "QueryFullProcessImageNameW"]
    pub fn query_full_process_image_name_w(
        process: Handle,
        flags: u32,
        path: *mut u16,
        size: *mut u32,
    ) -> i32;
    #[link_name = "CloseHandle"]
    pub fn close_handle(handle: Handle) -> i32;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    #[link_name = "DwmSetWindowAttribute"]
    pub fn dwm_set_window_attribute(
        hwnd: Hwnd,
        attribute: u32,
        value: *const c_void,
        size: u32,
    ) -> i32;
}

pub unsafe fn activate_window(hwnd: Hwnd) -> bool {
    if hwnd.is_null() || is_window(hwnd) == 0 {
        return false;
    }
    if get_foreground_window() == hwnd {
        return true;
    }

    let current_thread = get_current_thread_id();
    let foreground = get_foreground_window();
    let foreground_thread = if foreground.is_null() {
        0
    } else {
        get_window_thread_process_id(foreground, std::ptr::null_mut())
    };
    let target_thread = get_window_thread_process_id(hwnd, std::ptr::null_mut());

    let attached_foreground = foreground_thread != 0
        && foreground_thread != current_thread
        && attach_thread_input(current_thread, foreground_thread, 1) != 0;
    let attached_target = target_thread != 0
        && target_thread != current_thread
        && target_thread != foreground_thread
        && attach_thread_input(current_thread, target_thread, 1) != 0;

    if is_iconic(hwnd) != 0 {
        show_window(hwnd, SW_RESTORE);
    }
    bring_window_to_top(hwnd);
    set_foreground_window(hwnd);
    set_focus(hwnd);

    if attached_target {
        attach_thread_input(current_thread, target_thread, 0);
    }
    if attached_foreground {
        attach_thread_input(current_thread, foreground_thread, 0);
    }

    get_foreground_window() == hwnd
}

pub fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[allow(clippy::manual_dangling_ptr)]
pub fn int_resource(id: u16) -> *const u16 {
    id as usize as *const u16
}

pub const fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    red as u32 | ((green as u32) << 8) | ((blue as u32) << 16)
}

pub unsafe fn fill(hdc: Hdc, rect: Rect, color: u32) {
    let brush = create_solid_brush(color);
    fill_rect(hdc, &rect, brush);
    delete_object(brush);
}

pub unsafe fn rounded_fill(hdc: Hdc, rect: Rect, radius: i32, fill_color: u32, border_color: u32) {
    let brush = create_solid_brush(fill_color);
    let pen = create_pen(0, 1, border_color);
    let old_brush = select_object(hdc, brush);
    let old_pen = select_object(hdc, pen);
    round_rect(
        hdc,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        radius,
        radius,
    );
    select_object(hdc, old_brush);
    select_object(hdc, old_pen);
    delete_object(brush);
    delete_object(pen);
}

pub unsafe fn draw_text(
    hdc: Hdc,
    value: &str,
    mut rect: Rect,
    size: i32,
    weight: i32,
    color: u32,
    flags: u32,
) {
    let text = wide(value);
    let face = wide("Segoe UI");
    let render_size = size + 1;
    let font = create_font_w(
        -render_size,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        face.as_ptr(),
    );
    let old_font = select_object(hdc, font);
    set_bk_mode(hdc, TRANSPARENT);
    set_text_color(hdc, color);
    draw_text_w(hdc, text.as_ptr(), -1, &mut rect, flags);
    select_object(hdc, old_font);
    delete_object(font);
}

pub unsafe fn draw_text_measure(hdc: Hdc, value: &str, size: i32, weight: i32) -> (i32, i32) {
    let text = wide(value);
    let face = wide("Segoe UI");
    let font = create_font_w(
        -size,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        face.as_ptr(),
    );
    let old_font = select_object(hdc, font);
    let mut rect = Rect::default();
    draw_text_w(hdc, text.as_ptr(), -1, &mut rect, 0x0000_0400 | 0x0000_0010);
    select_object(hdc, old_font);
    delete_object(font);
    (rect.right, rect.bottom)
}

pub unsafe fn null_mut<T>() -> *mut T {
    ptr::null_mut()
}
