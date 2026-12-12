use crate::capture::{capture, find_bobber, pixel_change_ratio, CapturedImage, ScreenRect};
use crate::i18n::{tr, Language, Text};
use crate::input;
use crate::win32::{self, Hdc, Hwnd, Lparam, Rect, Wparam};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const WINDOW_WIDTH: i32 = 372;
const WINDOW_HEIGHT: i32 = 580;
const TIMER_ID: usize = 1;
const STOP_HOTKEY_ID: i32 = 1;
const BITE_CONFIRM_FRAMES: u8 = 3;
const BITE_CONFIRM_DELAY_MS: u64 = 1000;
const MAX_FIND_ATTEMPTS: u8 = 5;

struct GameProfile {
    max_fish_time_secs: u64,
    close_loot_delay_ms: u64,
    shift_click: bool,
}

const GAME_PROFILES: [GameProfile; 9] = [
    GameProfile {
        max_fish_time_secs: 19,
        close_loot_delay_ms: 1500,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 17,
        close_loot_delay_ms: 750,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 29,
        close_loot_delay_ms: 750,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 18,
        close_loot_delay_ms: 250,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 18,
        close_loot_delay_ms: 250,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 18,
        close_loot_delay_ms: 250,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 16,
        close_loot_delay_ms: 250,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 21,
        close_loot_delay_ms: 250,
        shift_click: false,
    },
    GameProfile {
        max_fish_time_secs: 29,
        close_loot_delay_ms: 250,
        shift_click: true,
    },
];

const BG: u32 = win32::rgb(18, 19, 24);
const HEADER: u32 = win32::rgb(28, 27, 31);
const PANEL: u32 = win32::rgb(31, 30, 36);
const FIELD: u32 = win32::rgb(41, 39, 47);
const BORDER: u32 = win32::rgb(73, 69, 79);
const TEXT: u32 = win32::rgb(230, 225, 229);
const MUTED: u32 = win32::rgb(202, 196, 208);
const ACCENT: u32 = win32::rgb(255, 180, 171);
const ACCENT_HOT: u32 = win32::rgb(255, 218, 214);
const WHITE: u32 = win32::rgb(255, 255, 255);
const BLACK: u32 = win32::rgb(105, 0, 5);
const GREEN: u32 = win32::rgb(108, 219, 156);

static APP_STATE: AtomicPtr<AppState> = AtomicPtr::new(std::ptr::null_mut());
static OVERLAY_START_X: AtomicI32 = AtomicI32::new(0);
static OVERLAY_START_Y: AtomicI32 = AtomicI32::new(0);
static OVERLAY_CURRENT_X: AtomicI32 = AtomicI32::new(0);
static OVERLAY_CURRENT_Y: AtomicI32 = AtomicI32::new(0);
static OVERLAY_DRAGGING: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
struct WindowTarget {
    hwnd: Hwnd,
    pid: u32,
    title: String,
    process: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ZoneKind {
    Fishing = 0,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyField {
    Fishing,
    Stop,
}

#[derive(Clone, Copy)]
struct Layout {
    game: Rect,
    fishing_key: Rect,
    stop_key: Rect,
    fishing_zone: Rect,
    advanced: Rect,
    start: Rect,
    process_dropdown: Rect,
    language: Rect,
}

pub struct AppState {
    game_index: usize,
    fishing_key: u32,
    stop_key: u32,
    fishing_zone: Option<ScreenRect>,
    advanced: bool,
    editing_key: Option<KeyField>,
    running: bool,
    rng: u64,
    cast_pending: bool,
    cast_started: Option<Instant>,
    next_cast: Option<Instant>,
    next_capture: Option<Instant>,
    bobber_point: Option<(i32, i32)>,
    previous_patch: Option<CapturedImage>,
    pixel_match_max: f64,
    bobber_locked_at: Option<Instant>,
    bite_detected_at: Option<Instant>,
    bite_streak: u8,
    loot_close_at: Option<Instant>,
    bobber_local_point: Option<(i32, i32)>,
    bobber_motion_max: i32,
    find_attempts: u8,
    pause_until: Option<Instant>,
    next_random_sleep: Option<Instant>,
    target_hwnd: Hwnd,
    target_pid: Option<u32>,
    target_title: String,
    target_process: String,
    process_options: Vec<WindowTarget>,
    process_dropdown_open: bool,
    process_scroll: usize,
    language: Language,
    language_dropdown_open: bool,
    window_name: String,
    app_icon: win32::Hicon,
    log: Vec<String>,
}

impl AppState {
    fn game_profile(&self) -> &'static GameProfile {
        &GAME_PROFILES[self.game_index.min(GAME_PROFILES.len() - 1)]
    }

    fn load() -> Self {
        let mut state = Self {
            game_index: 2,
            fishing_key: 0x31,
            stop_key: 0x2e,
            fishing_zone: None,
            advanced: false,
            editing_key: None,
            running: false,
            rng: 0x5a17_d3c9_8e2b_41f7,
            cast_pending: false,
            cast_started: None,
            next_cast: None,
            next_capture: None,
            bobber_point: None,
            previous_patch: None,
            pixel_match_max: 0.0,
            bobber_locked_at: None,
            bite_detected_at: None,
            bite_streak: 0,
            loot_close_at: None,
            bobber_local_point: None,
            bobber_motion_max: 0,
            find_attempts: 0,
            pause_until: None,
            next_random_sleep: None,
            target_hwnd: std::ptr::null_mut(),
            target_pid: None,
            target_title: String::new(),
            target_process: String::new(),
            process_options: Vec::new(),
            process_dropdown_open: false,
            process_scroll: 0,
            language: Language::default(),
            language_dropdown_open: false,
            window_name: generate_window_name(),
            app_icon: std::ptr::null_mut(),
            log: vec![
                "Native Rust build active.".to_owned(),
                "No JavaScript, Electron, Node or nut.js.".to_owned(),
            ],
        };
        state.load_file();
        state
    }

    fn settings_path() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        let directory = PathBuf::from(appdata).join("AutoFishNative");
        let _ = fs::create_dir_all(&directory);
        Some(directory.join("settings.ini"))
    }

    fn load_file(&mut self) {
        let Some(path) = Self::settings_path() else {
            return;
        };
        let Ok(content) = fs::read_to_string(path) else {
            return;
        };
        for line in content.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key {
                "game" => self.game_index = value.parse().unwrap_or(self.game_index),
                "fishing_key" => self.fishing_key = value.parse().unwrap_or(self.fishing_key),
                "stop_key" => self.stop_key = value.parse().unwrap_or(self.stop_key),
                "zone" => self.fishing_zone = parse_zone(value),
                "target_pid" => self.target_pid = value.parse().ok(),
                "target_title" => self.target_title = value.to_owned(),
                "target_process" => self.target_process = value.to_owned(),
                "language" => self.language = Language::from_code(value),
                _ => {}
            }
        }
    }

    pub fn save_file(&self) {
        let Some(path) = Self::settings_path() else {
            return;
        };
        let content = format!(
            "game={}\nfishing_key={}\nstop_key={}\nzone={}\ntarget_pid={}\ntarget_title={}\ntarget_process={}\nlanguage={}\n",
            self.game_index,
            self.fishing_key,
            self.stop_key,
            format_zone(self.fishing_zone),
            self.target_pid
                .map(|pid| pid.to_string())
                .unwrap_or_default(),
            sanitize_setting(&self.target_title),
            sanitize_setting(&self.target_process),
            self.language.code(),
        );
        let _ = fs::write(path, content);
    }

    fn add_log(&mut self, message: impl Into<String>) {
        self.log.push(message.into());
        if self.log.len() > 6 {
            self.log.remove(0);
        }
    }

    fn toggle_running(&mut self, hwnd: Hwnd) {
        if self.running {
            self.stop_bot(hwnd, "Stopped by user.");
            return;
        }
        if !self.ensure_target_window() {
            self.add_log("Choose the game window in Advanced Settings first.");
            return;
        }
        let Some(zone) = self.fishing_zone else {
            self.add_log("Set Fishing Zone before starting.");
            return;
        };
        if zone.width < 20 || zone.height < 20 {
            self.add_log("Fishing Zone is too small.");
            return;
        }
        self.running = true;
        self.cast_pending = false;
        self.cast_started = None;
        self.next_cast = Some(Instant::now());
        self.next_capture = None;
        self.bobber_point = None;
        self.previous_patch = None;
        self.pixel_match_max = 0.0;
        self.bobber_locked_at = None;
        self.bite_detected_at = None;
        self.bite_streak = 0;
        self.loot_close_at = None;
        self.find_attempts = 0;
        self.pause_until = None;
        self.next_random_sleep =
            Some(Instant::now() + Duration::from_millis(self.random_delay(60_000, 180_000)));
        unsafe {
            win32::register_hot_key(hwnd, STOP_HOTKEY_ID, 0, self.stop_key);
        }
        self.focus_target_window();
        self.add_log(format!(
            "Started native target PID {} using Win32 SendInput.",
            self.target_pid.unwrap_or_default()
        ));
    }

    fn stop_bot(&mut self, hwnd: Hwnd, message: &str) {
        self.running = false;
        self.cast_pending = false;
        self.cast_started = None;
        self.next_cast = None;
        self.next_capture = None;
        self.bobber_point = None;
        self.previous_patch = None;
        self.pixel_match_max = 0.0;
        self.bobber_locked_at = None;
        self.bite_detected_at = None;
        self.bite_streak = 0;
        self.loot_close_at = None;
        self.find_attempts = 0;
        self.pause_until = None;
        self.next_random_sleep = None;
        unsafe {
            win32::unregister_hot_key(hwnd, STOP_HOTKEY_ID);
        }
        self.add_log(message);
    }

    fn tick(&mut self) -> bool {
        if !self.running {
            return false;
        }
        let mut visual_change = false;
        let now = Instant::now();
        if let Some(pause_until) = self.pause_until {
            if now < pause_until {
                return false;
            }
            self.pause_until = None;
            self.add_log("Random sleep finished; resuming loop.".to_owned());
            return true;
        }
        if self.bite_detected_at.is_none()
            && self.loot_close_at.is_none()
            && !self.cast_pending
            && self
                .next_random_sleep
                .is_some_and(|next_sleep| now >= next_sleep)
        {
            let sleep_for = self.random_delay(1_000, 15_000);
            self.pause_until = Some(now + Duration::from_millis(sleep_for));
            self.next_random_sleep =
                Some(now + Duration::from_millis(self.random_delay(60_000, 180_000)));
            self.add_log(format!("Random sleep {:.1}s.", sleep_for as f64 / 1000.0));
            return true;
        }
        if let Some(bite_started) = self.bite_detected_at {
            let elapsed = now.duration_since(bite_started);
            if elapsed < Duration::from_millis(BITE_CONFIRM_DELAY_MS) {
                return false;
            }
            if !self.ensure_target_window() {
                self.stop_bot(
                    std::ptr::null_mut(),
                    "Target game window disappeared before collection.",
                );
                return true;
            }
            let Some((x, y)) = self.bobber_point else {
                self.bite_detected_at = None;
                self.bite_streak = 0;
                return true;
            };
            self.focus_target_window();
            input::right_click_at(x, y, self.game_profile().shift_click);
            self.add_log(format!(
                "Bite confirmed for {:.1}s; right-click collected at {x},{y}.",
                elapsed.as_secs_f64()
            ));
            self.bobber_point = None;
            self.previous_patch = None;
            self.pixel_match_max = 0.0;
            self.bobber_locked_at = None;
            self.bite_detected_at = None;
            self.bite_streak = 0;
            self.bobber_local_point = None;
            self.bobber_motion_max = 0;
            self.loot_close_at =
                Some(now + Duration::from_millis(self.game_profile().close_loot_delay_ms));
            self.cast_pending = false;
            self.next_cast = None;
            return true;
        }
        if let Some(close_at) = self.loot_close_at {
            if now < close_at {
                return false;
            }
            self.loot_close_at = None;
            self.next_cast = Some(now + Duration::from_millis(self.random_delay(150, 400)));
            self.add_log("Catch delay complete; preparing next cast.".to_owned());
            return true;
        }
        if self.next_cast.is_some_and(|time| now >= time) {
            if !self.ensure_target_window() {
                self.stop_bot(
                    std::ptr::null_mut(),
                    "Target game window is no longer available.",
                );
                return true;
            }
            self.focus_target_window();
            if self.cast_pending {
                self.add_log("Recasting after timeout.");
            } else {
                self.add_log("Casting...");
            }
            visual_change = true;
            input::press_key(self.fishing_key);
            self.cast_pending = true;
            self.cast_started = Some(now);
            self.next_cast = None;
            self.next_capture = Some(now + Duration::from_millis(2400));
            self.bobber_point = None;
            self.previous_patch = None;
            self.pixel_match_max = 0.0;
            self.bobber_locked_at = None;
            self.bite_detected_at = None;
            self.bite_streak = 0;
            self.bobber_local_point = None;
            self.bobber_motion_max = 0;
            self.find_attempts = 0;
        }

        if self.cast_started.is_some_and(|started| {
            now.duration_since(started)
                > Duration::from_secs(self.game_profile().max_fish_time_secs)
        }) {
            self.cast_pending = false;
            self.cast_started = None;
            self.next_capture = None;
            self.bobber_point = None;
            self.previous_patch = None;
            self.bobber_locked_at = None;
            self.bite_detected_at = None;
            self.bite_streak = 0;
            self.bobber_local_point = None;
            self.bobber_motion_max = 0;
            self.add_log("Fish check timed out; recasting.".to_owned());
            self.next_cast = Some(now + Duration::from_millis(self.random_delay(500, 5_000)));
            return true;
        }

        if self
            .next_capture
            .is_some_and(|next_capture| now >= next_capture)
        {
            let Some(zone) = self.fishing_zone else {
                self.stop_bot(std::ptr::null_mut(), "Fishing Zone disappeared.");
                return true;
            };
            if self.bobber_point.is_none() {
                if let Some(image) = capture(zone) {
                    if let Some(point) = find_bobber(&image, "red") {
                        self.find_attempts = 0;
                        let absolute_x = zone.x + point.x;
                        let absolute_y = zone.y + point.y;
                        let patch_zone = ScreenRect {
                            x: (absolute_x - 25).max(zone.x),
                            y: (absolute_y - 25).max(zone.y),
                            width: 50.min(zone.x + zone.width - absolute_x),
                            height: 50.min(zone.y + zone.height - absolute_y),
                        };
                        self.previous_patch = capture(patch_zone);
                        self.pixel_match_max = 0.0;
                        self.bobber_motion_max = 0;
                        self.bobber_local_point = self
                            .previous_patch
                            .as_ref()
                            .and_then(|image| find_bobber(image, "red"))
                            .map(|point| (point.x, point.y));
                        self.bobber_locked_at = Some(now);
                        self.bite_detected_at = None;
                        self.bite_streak = 0;
                        self.bobber_point = Some((absolute_x, absolute_y));
                        self.add_log(format!(
                            "Bobber locked at {absolute_x},{absolute_y} (score {}).",
                            point.score
                        ));
                        visual_change = true;
                        self.next_capture = Some(now + Duration::from_millis(85));
                    } else {
                        if self.failed_bobber_find(now) {
                            return true;
                        }
                    }
                } else {
                    if self.failed_bobber_find(now) {
                        return true;
                    }
                }
            } else if let (Some(point), Some(previous)) =
                (self.bobber_point, self.previous_patch.as_ref())
            {
                let patch_zone = ScreenRect {
                    x: (point.0 - 25).max(zone.x),
                    y: (point.1 - 25).max(zone.y),
                    width: 50.min(zone.x + zone.width - point.0),
                    height: 50.min(zone.y + zone.height - point.1),
                };
                if let Some(current) = capture(patch_zone) {
                    let change = pixel_change_ratio(previous, &current);
                    let current_local =
                        find_bobber(&current, "red").map(|point| (point.x, point.y));
                    let vertical_delta = match (self.bobber_local_point, current_local) {
                        (Some(previous_point), Some(current_point)) => {
                            (previous_point.1 - current_point.1).abs()
                        }
                        _ => 0,
                    };
                    let elapsed = self
                        .bobber_locked_at
                        .map(|started| now.duration_since(started))
                        .unwrap_or_default();
                    self.previous_patch = Some(current);
                    self.bobber_local_point = current_local;
                    if elapsed < Duration::from_millis(1250) {
                        self.pixel_match_max = self.pixel_match_max.max(change);
                        self.bobber_motion_max = self.bobber_motion_max.max(vertical_delta);
                        self.bite_streak = 0;
                    } else {
                        let trigger = self.pixel_match_max + (self.pixel_match_max * 0.25) + 0.002;
                        let vertical_trigger = self.bobber_motion_max + 2;
                        if change > trigger || vertical_delta > vertical_trigger {
                            self.bite_streak = self.bite_streak.saturating_add(1);
                            if self.bite_streak >= BITE_CONFIRM_FRAMES {
                                self.bite_detected_at = Some(now);
                                self.add_log(format!(
                                    "Bite wobble confirmed at {},{}; waiting 1.0s before collection.",
                                    point.0, point.1
                                ));
                            }
                            visual_change = true;
                        } else {
                            self.bite_streak = 0;
                        }
                    }
                } else {
                    self.bobber_point = None;
                    self.previous_patch = None;
                    self.bobber_locked_at = None;
                    self.bite_detected_at = None;
                    self.bite_streak = 0;
                    self.bobber_local_point = None;
                    self.bobber_motion_max = 0;
                }
            }
            self.next_capture = Some(now + Duration::from_millis(85));
        }
        visual_change
    }

    fn ensure_target_window(&mut self) -> bool {
        let Some(pid) = self.target_pid else {
            return false;
        };
        unsafe {
            if !self.target_hwnd.is_null() && win32::is_window(self.target_hwnd) != 0 {
                let mut current_pid = 0_u32;
                win32::get_window_thread_process_id(self.target_hwnd, &mut current_pid);
                if current_pid == pid {
                    return true;
                }
            }
        }
        let windows = enumerate_window_targets();
        let selected = windows.into_iter().find(|window| {
            window.pid == pid && (self.target_title.is_empty() || window.title == self.target_title)
        });
        let Some(window) = selected else {
            self.target_hwnd = std::ptr::null_mut();
            return false;
        };
        self.apply_target(window);
        true
    }

    fn failed_bobber_find(&mut self, now: Instant) -> bool {
        self.find_attempts = self.find_attempts.saturating_add(1);
        if self.find_attempts >= MAX_FIND_ATTEMPTS {
            self.find_attempts = 0;
            self.cast_pending = false;
            self.cast_started = None;
            self.next_capture = None;
            self.next_cast = Some(now + Duration::from_millis(self.random_delay(500, 5_000)));
            self.add_log("Bobber not found after 5 attempts; recasting.".to_owned());
            true
        } else {
            self.next_capture = Some(now + Duration::from_millis(250));
            false
        }
    }

    fn focus_target_window(&self) {
        if !self.target_hwnd.is_null() {
            unsafe {
                win32::set_foreground_window(self.target_hwnd);
            }
        }
    }

    fn apply_target(&mut self, target: WindowTarget) {
        self.target_hwnd = target.hwnd;
        self.target_pid = Some(target.pid);
        self.target_title = target.title;
        self.target_process = target.process;
        self.save_file();
    }

    fn random_delay(&mut self, min: u64, max: u64) -> u64 {
        self.rng = self
            .rng
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        min + self.rng % (max.saturating_sub(min) + 1)
    }

    fn set_zone(&mut self, kind: ZoneKind, zone: ScreenRect) {
        if zone.width < 20 || zone.height < 20 {
            self.add_log("Zone selection was too small.");
            return;
        }
        let ZoneKind::Fishing = kind;
        self.fishing_zone = Some(zone);
        self.add_log(format!(
            "Fishing Zone set: {},{} {}x{}.",
            zone.x, zone.y, zone.width, zone.height
        ));
        self.save_file();
    }

    fn on_mouse_down(&mut self, hwnd: Hwnd, x: i32, y: i32) {
        let layout = layout();
        if self.language_dropdown_open {
            let menu = language_dropdown_list();
            if menu.contains(x, y) {
                let row = (y - menu.top) / 30;
                self.language = if row == 0 {
                    Language::English
                } else {
                    Language::Chinese
                };
                self.language_dropdown_open = false;
                self.save_file();
                return;
            }
            self.language_dropdown_open = false;
            if !layout.language.contains(x, y) {
                return;
            }
        }
        if layout.language.contains(x, y) {
            self.language_dropdown_open = true;
            self.save_file();
            return;
        }
        if self.advanced {
            let mut client = Rect::default();
            unsafe {
                win32::get_client_rect(hwnd, &mut client);
            }
            if advanced_back_rect(client.width(), client.height()).contains(x, y) {
                self.advanced = false;
                self.editing_key = None;
                self.process_dropdown_open = false;
            } else if layout.game.contains(x, y) {
                self.game_index = (self.game_index + 1) % GAMES.len();
                self.add_log(format!("Game profile: {}.", GAMES[self.game_index]));
            } else if layout.process_dropdown.contains(x, y) {
                self.process_options = enumerate_window_targets();
                self.process_dropdown_open = !self.process_dropdown_open;
                self.process_scroll = 0;
            } else if self.process_dropdown_open {
                let list = process_dropdown_list();
                if list.contains(x, y) {
                    let row = ((y - list.top) / 32) as usize;
                    let index = self.process_scroll + row;
                    if row < 5 && index < self.process_options.len() {
                        let target = self.process_options[index].clone();
                        self.apply_target(target);
                        self.add_log(format!(
                            "Target selected: {} [PID {}].",
                            self.target_title,
                            self.target_pid.unwrap_or_default()
                        ));
                        self.process_dropdown_open = false;
                    } else {
                        self.process_dropdown_open = false;
                    }
                }
            }
            return;
        }
        if layout.fishing_key.contains(x, y) {
            self.editing_key = Some(KeyField::Fishing);
            self.add_log("Press a key for Fishing Key.");
        } else if layout.stop_key.contains(x, y) {
            self.editing_key = Some(KeyField::Stop);
            self.add_log("Press a key for Stop Key.");
        } else if layout.fishing_zone.contains(x, y) {
            unsafe {
                show_zone_overlay(hwnd);
            }
        } else if layout.advanced.contains(x, y) {
            self.advanced = true;
            self.editing_key = None;
            self.process_options = enumerate_window_targets();
            self.process_scroll = 0;
            self.process_dropdown_open = false;
        } else if layout.start.contains(x, y) {
            self.toggle_running(hwnd);
        }
    }

    fn on_mouse_move(&mut self, _x: i32) -> bool {
        false
    }

    fn on_mouse_up(&mut self) {}

    fn on_key(&mut self, virtual_key: u32) {
        if virtual_key == win32::VK_ESCAPE {
            self.editing_key = None;
            if self.advanced {
                self.advanced = false;
            }
            return;
        }
        let Some(field) = self.editing_key.take() else {
            return;
        };
        match field {
            KeyField::Fishing => self.fishing_key = virtual_key,
            KeyField::Stop => self.stop_key = virtual_key,
        }
        self.add_log(format!(
            "{} set to {}.",
            match field {
                KeyField::Fishing => "Fishing Key",
                KeyField::Stop => "Stop Key",
            },
            key_name(self.language, virtual_key)
        ));
        self.save_file();
    }

    fn render(&self, hdc: Hdc, width: i32, height: i32) {
        unsafe {
            win32::fill(hdc, Rect::new(0, 0, width, height), BG);
            win32::fill(hdc, Rect::new(0, 0, width, 72), HEADER);
            win32::fill(hdc, Rect::new(0, 70, width, 72), BORDER);
            win32::draw_icon_ex(
                hdc,
                16,
                20,
                self.app_icon,
                32,
                32,
                0,
                std::ptr::null_mut(),
                win32::DI_NORMAL,
            );
            win32::draw_text(
                hdc,
                &self.window_name,
                Rect::new(56, 10, width - 116, 62),
                20,
                700,
                TEXT,
                win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
            );
            draw_language_combo(hdc, layout().language, self.language.display_name());
            if self.advanced {
                self.render_advanced(hdc, width, height);
            } else {
                self.render_main(hdc, width, height);
            }
            if self.language_dropdown_open {
                let menu = language_dropdown_list();
                win32::rounded_fill(hdc, menu, 8, PANEL, BORDER);
                for (index, language) in [Language::English, Language::Chinese].iter().enumerate() {
                    let y = menu.top + index as i32 * 30;
                    let row = Rect::new(menu.left + 4, y + 3, menu.right - 4, y + 28);
                    if *language == self.language {
                        win32::rounded_fill(hdc, row, 6, FIELD, BORDER);
                    }
                    win32::draw_text(
                        hdc,
                        language.display_name(),
                        Rect::new(row.left + 8, row.top, row.right - 8, row.bottom),
                        10,
                        600,
                        TEXT,
                        win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
                    );
                }
            }
        }
    }

    unsafe fn render_main(&self, hdc: Hdc, width: i32, _height: i32) {
        let layout = layout();
        let connection = Rect::new(12, 84, width - 12, 166);
        win32::rounded_fill(hdc, connection, 6, PANEL, BORDER);
        win32::draw_text(
            hdc,
            &format!("1  {}", tr(self.language, Text::GameWindow)),
            Rect::new(24, 92, 210, 112),
            11,
            800,
            TEXT,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        let target_text = if self.target_process.is_empty() {
            tr(self.language, Text::NoGameWindow).to_owned()
        } else {
            format!(
                "{}  [PID {}]",
                self.target_process,
                self.target_pid.unwrap_or_default()
            )
        };
        win32::draw_text(
            hdc,
            &target_text,
            Rect::new(24, 116, 210, 146),
            10,
            600,
            if self.target_process.is_empty() {
                ACCENT
            } else {
                GREEN
            },
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_END_ELLIPSIS | win32::DT_SINGLELINE,
        );
        draw_button(
            hdc,
            layout.advanced,
            tr(self.language, Text::AdvancedSettings),
            true,
            false,
        );

        let zone_panel = Rect::new(12, 178, width - 12, 260);
        win32::rounded_fill(hdc, zone_panel, 6, PANEL, BORDER);
        win32::draw_text(
            hdc,
            &format!("2  {}", tr(self.language, Text::FishingZone)),
            Rect::new(24, 186, 210, 208),
            11,
            800,
            TEXT,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        let zone_text = self
            .fishing_zone
            .map(|zone| format!("{} x {}  @ {},{}", zone.width, zone.height, zone.x, zone.y))
            .unwrap_or_else(|| tr(self.language, Text::NotSet).to_owned());
        win32::draw_text(
            hdc,
            &zone_text,
            Rect::new(24, 212, 210, 244),
            10,
            600,
            if self.fishing_zone.is_some() {
                GREEN
            } else {
                ACCENT
            },
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_END_ELLIPSIS | win32::DT_SINGLELINE,
        );
        draw_tonal_button(
            hdc,
            layout.fishing_zone,
            tr(self.language, Text::SelectZone),
        );

        let key_panel = Rect::new(12, 272, width - 12, 386);
        win32::rounded_fill(hdc, key_panel, 6, PANEL, BORDER);
        win32::draw_text(
            hdc,
            &format!("3  {}", tr(self.language, Text::KeyBindings)),
            Rect::new(24, 280, width - 24, 300),
            11,
            800,
            TEXT,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        draw_label_box(
            hdc,
            tr(self.language, Text::FishingKey),
            layout.fishing_key,
            &key_name(self.language, self.fishing_key),
        );
        draw_label_box(
            hdc,
            tr(self.language, Text::StopKey),
            layout.stop_key,
            &key_name(self.language, self.stop_key),
        );

        let (status, status_color) = if self.running {
            (tr(self.language, Text::Running), GREEN)
        } else if self.target_process.is_empty() {
            (tr(self.language, Text::SelectGameWindow), ACCENT)
        } else if self.fishing_zone.is_none() {
            (tr(self.language, Text::SelectFishingZone), ACCENT)
        } else {
            (tr(self.language, Text::Ready), GREEN)
        };
        let status_rect = Rect::new(14, 392, width - 14, 420);
        win32::rounded_fill(
            hdc,
            status_rect,
            8,
            if status_color == GREEN { FIELD } else { PANEL },
            BORDER,
        );
        win32::draw_text(
            hdc,
            status,
            Rect::new(24, 394, width - 24, 418),
            9,
            600,
            status_color,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        let start_color = if self.running { FIELD } else { ACCENT };
        let start_text = if self.running { ACCENT } else { BLACK };
        win32::rounded_fill(hdc, layout.start, 24, start_color, start_color);
        win32::draw_text(
            hdc,
            if self.running {
                tr(self.language, Text::Stop)
            } else {
                tr(self.language, Text::Start)
            },
            Rect::new(
                layout.start.left,
                layout.start.top + 2,
                layout.start.right,
                layout.start.bottom,
            ),
            31,
            900,
            start_text,
            win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
    }

    unsafe fn render_advanced(&self, hdc: Hdc, width: i32, height: i32) {
        let panel = Rect::new(12, 82, width - 12, height - 56);
        win32::rounded_fill(hdc, panel, 6, PANEL, BORDER);
        win32::draw_text(
            hdc,
            tr(self.language, Text::AdvancedSettingsTitle),
            Rect::new(24, 92, panel.right - 20, 120),
            19,
            800,
            TEXT,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        let layout = layout();
        win32::draw_text(
            hdc,
            tr(self.language, Text::GameProfile),
            Rect::new(22, 126, panel.right - 22, 144),
            9,
            700,
            MUTED,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        draw_combo(hdc, layout.game, GAMES[self.game_index]);
        win32::draw_text(
            hdc,
            tr(self.language, Text::TargetGameProcess),
            Rect::new(22, 190, panel.right - 22, 212),
            9,
            700,
            MUTED,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        win32::rounded_fill(hdc, layout.process_dropdown, 8, FIELD, BORDER);
        let selected = if self.target_process.is_empty() {
            tr(self.language, Text::SelectOneProcess).to_owned()
        } else {
            format!(
                "{}  [PID {}]",
                self.target_process,
                self.target_pid.unwrap_or_default()
            )
        };
        win32::draw_text(
            hdc,
            &selected,
            Rect::new(
                layout.process_dropdown.left + 10,
                layout.process_dropdown.top + 2,
                layout.process_dropdown.right - 30,
                layout.process_dropdown.bottom - 2,
            ),
            10,
            700,
            if self.target_process.is_empty() {
                MUTED
            } else {
                TEXT
            },
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_END_ELLIPSIS | win32::DT_SINGLELINE,
        );
        win32::draw_text(
            hdc,
            if self.process_dropdown_open { "^" } else { "v" },
            Rect::new(
                layout.process_dropdown.right - 28,
                layout.process_dropdown.top + 2,
                layout.process_dropdown.right - 8,
                layout.process_dropdown.bottom - 2,
            ),
            11,
            800,
            MUTED,
            win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        if self.process_dropdown_open {
            let list = process_dropdown_list();
            win32::rounded_fill(hdc, list, 8, PANEL, BORDER);
            if self.process_options.is_empty() {
                win32::draw_text(
                    hdc,
                    tr(self.language, Text::NoProcessWindows),
                    list,
                    10,
                    600,
                    ACCENT,
                    win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
                );
            } else {
                for (row, window) in self
                    .process_options
                    .iter()
                    .skip(self.process_scroll)
                    .take(5)
                    .enumerate()
                {
                    let y = list.top + row as i32 * 32;
                    let is_selected =
                        self.target_pid == Some(window.pid) && self.target_title == window.title;
                    let row_rect = Rect::new(list.left + 4, y + 3, list.right - 4, y + 30);
                    if is_selected {
                        win32::rounded_fill(hdc, row_rect, 6, win32::rgb(68, 38, 42), BORDER);
                    }
                    win32::draw_text(
                        hdc,
                        &format!("{}  [{}]", window.process, window.pid),
                        Rect::new(row_rect.left + 8, row_rect.top, 190, row_rect.bottom),
                        9,
                        700,
                        if is_selected { ACCENT } else { TEXT },
                        win32::DT_LEFT
                            | win32::DT_VCENTER
                            | win32::DT_END_ELLIPSIS
                            | win32::DT_SINGLELINE,
                    );
                    win32::draw_text(
                        hdc,
                        &window.title,
                        Rect::new(190, row_rect.top, row_rect.right - 8, row_rect.bottom),
                        9,
                        400,
                        MUTED,
                        win32::DT_LEFT
                            | win32::DT_VCENTER
                            | win32::DT_END_ELLIPSIS
                            | win32::DT_SINGLELINE,
                    );
                }
            }
        }
        if !self.target_title.is_empty() {
            win32::draw_text(
                hdc,
                &format!("{} {}", tr(self.language, Text::Window), self.target_title),
                Rect::new(24, 426, panel.right - 24, 444),
                9,
                500,
                MUTED,
                win32::DT_LEFT | win32::DT_VCENTER | win32::DT_END_ELLIPSIS | win32::DT_SINGLELINE,
            );
        }
        win32::draw_text(
            hdc,
            tr(self.language, Text::RuntimeInfo),
            Rect::new(24, 446, panel.right - 24, 464),
            8,
            500,
            MUTED,
            win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
        );
        let back = advanced_back_rect(width, height);
        draw_button(hdc, back, tr(self.language, Text::Back), true, false);
    }
}
const GAMES: [&str; 9] = [
    "Retail",
    "Cata Classic",
    "Classic",
    "Leg",
    "MoP",
    "Cata",
    "LK Private",
    "TBC",
    "Vanilla",
];

fn layout() -> Layout {
    Layout {
        game: Rect::new(22, 148, 348, 180),
        fishing_key: Rect::new(22, 304, 348, 334),
        stop_key: Rect::new(22, 342, 348, 372),
        fishing_zone: Rect::new(222, 208, 348, 246),
        advanced: Rect::new(222, 116, 348, 154),
        start: Rect::new(12, 432, 348, 522),
        process_dropdown: Rect::new(22, 218, 348, 258),
        language: Rect::new(254, 16, 360, 48),
    }
}

fn advanced_back_rect(width: i32, height: i32) -> Rect {
    Rect::new(12, height - 48, width - 12, height - 8)
}

fn process_dropdown_list() -> Rect {
    Rect::new(22, 260, 348, 420)
}

fn language_dropdown_list() -> Rect {
    Rect::new(250, 52, 360, 112)
}

fn generate_window_name() -> String {
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    let mut state = now ^ ((std::process::id() as u64) << 32) ^ 0x9e37_79b9_7f4a_7c15;
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    let length = 5 + (state as usize % 10);
    let mut name = String::with_capacity(length);
    for _ in 0..length {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        name.push(CHARS[(state as usize) % CHARS.len()] as char);
    }
    name
}

pub unsafe fn install(state: AppState) -> *mut AppState {
    let boxed = Box::new(state);
    let pointer = Box::into_raw(boxed);
    APP_STATE.store(pointer, Ordering::SeqCst);
    pointer
}

pub unsafe fn uninstall(pointer: *mut AppState) {
    if pointer.is_null() {
        return;
    }
    APP_STATE.store(std::ptr::null_mut(), Ordering::SeqCst);
    drop(Box::from_raw(pointer));
}

pub unsafe fn state_mut() -> Option<&'static mut AppState> {
    APP_STATE.load(Ordering::SeqCst).as_mut()
}

pub struct AppWindow;

impl AppWindow {
    pub fn new() -> Self {
        let mut state = AppState::load();
        unsafe {
            let instance = win32::get_module_handle_w(std::ptr::null());
            state.app_icon = win32::load_image_w(
                instance,
                win32::int_resource(1),
                win32::IMAGE_ICON,
                32,
                32,
                0,
            );
        }
        unsafe {
            install(state);
        }
        Self
    }

    pub fn width(&self) -> i32 {
        WINDOW_WIDTH
    }

    pub fn height(&self) -> i32 {
        WINDOW_HEIGHT
    }

    pub fn title(&self) -> String {
        unsafe {
            state_mut()
                .map(|state| state.window_name.clone())
                .unwrap_or_else(|| "AutoFish".to_owned())
        }
    }

    pub fn drop_state(&mut self) {
        let pointer = APP_STATE.load(Ordering::SeqCst);
        unsafe {
            uninstall(pointer);
        }
    }
}

impl Drop for AppWindow {
    fn drop(&mut self) {
        self.drop_state();
    }
}

unsafe fn draw_combo(hdc: Hdc, rect: Rect, value: &str) {
    win32::rounded_fill(hdc, rect, 8, FIELD, BORDER);
    win32::draw_text(
        hdc,
        value,
        Rect::new(
            rect.left + 10,
            rect.top + 2,
            rect.right - 20,
            rect.bottom - 2,
        ),
        10,
        600,
        TEXT,
        win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
    win32::draw_text(
        hdc,
        "v",
        Rect::new(
            rect.right - 20,
            rect.top + 2,
            rect.right - 5,
            rect.bottom - 2,
        ),
        11,
        700,
        MUTED,
        win32::DT_RIGHT | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
}

unsafe fn draw_language_combo(hdc: Hdc, rect: Rect, value: &str) {
    win32::rounded_fill(hdc, rect, 8, FIELD, BORDER);
    let text_width = if value == "English" { 44 } else { 28 };
    let arrow_left = (rect.left + 10 + text_width + 10).min(rect.right - 18);
    win32::draw_text(
        hdc,
        value,
        Rect::new(
            rect.left + 10,
            rect.top + 2,
            arrow_left - 10,
            rect.bottom - 2,
        ),
        10,
        600,
        TEXT,
        win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
    win32::draw_text(
        hdc,
        "v",
        Rect::new(arrow_left, rect.top + 2, rect.right - 6, rect.bottom - 2),
        10,
        700,
        MUTED,
        win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
}

unsafe fn draw_label_box(hdc: Hdc, label: &str, rect: Rect, value: &str) {
    win32::draw_text(
        hdc,
        label,
        Rect::new(rect.left, rect.top + 2, rect.left + 92, rect.bottom - 2),
        10,
        600,
        MUTED,
        win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
    win32::rounded_fill(
        hdc,
        Rect::new(rect.left + 94, rect.top, rect.right, rect.bottom),
        8,
        FIELD,
        BORDER,
    );
    win32::draw_text(
        hdc,
        value,
        Rect::new(
            rect.left + 101,
            rect.top + 1,
            rect.right - 8,
            rect.bottom - 1,
        ),
        10,
        600,
        TEXT,
        win32::DT_LEFT | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
}

unsafe fn draw_button(hdc: Hdc, rect: Rect, label: &str, enabled: bool, active: bool) {
    win32::rounded_fill(
        hdc,
        rect,
        20,
        if !enabled {
            PANEL
        } else if active {
            ACCENT
        } else {
            PANEL
        },
        if active { ACCENT } else { BORDER },
    );
    win32::draw_text(
        hdc,
        label,
        Rect::new(rect.left + 5, rect.top + 2, rect.right - 5, rect.bottom - 2),
        10,
        700,
        if !enabled {
            MUTED
        } else if active {
            BLACK
        } else {
            TEXT
        },
        win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
}

unsafe fn draw_tonal_button(hdc: Hdc, rect: Rect, label: &str) {
    win32::rounded_fill(hdc, rect, 20, FIELD, BORDER);
    win32::draw_text(
        hdc,
        label,
        Rect::new(rect.left + 8, rect.top + 2, rect.right - 8, rect.bottom - 2),
        10,
        700,
        TEXT,
        win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
}

fn parse_zone(value: &str) -> Option<ScreenRect> {
    let parts = value
        .split(',')
        .filter_map(|part| part.parse::<i32>().ok())
        .collect::<Vec<_>>();
    (parts.len() == 4).then_some(ScreenRect {
        x: parts[0],
        y: parts[1],
        width: parts[2],
        height: parts[3],
    })
}

fn format_zone(zone: Option<ScreenRect>) -> String {
    zone.map(|zone| format!("{},{},{},{}", zone.x, zone.y, zone.width, zone.height))
        .unwrap_or_else(|| "0,0,0,0".to_owned())
}

fn key_name(language: Language, virtual_key: u32) -> String {
    match virtual_key {
        0x08 => if language == Language::Chinese {
            "退格"
        } else {
            "backspace"
        }
        .to_owned(),
        0x09 => if language == Language::Chinese {
            "制表"
        } else {
            "tab"
        }
        .to_owned(),
        0x0d => if language == Language::Chinese {
            "回车"
        } else {
            "enter"
        }
        .to_owned(),
        0x1b => "escape".to_owned(),
        0x20 => if language == Language::Chinese {
            "空格"
        } else {
            "space"
        }
        .to_owned(),
        0x25 => if language == Language::Chinese {
            "左"
        } else {
            "left"
        }
        .to_owned(),
        0x26 => if language == Language::Chinese {
            "上"
        } else {
            "up"
        }
        .to_owned(),
        0x27 => if language == Language::Chinese {
            "右"
        } else {
            "right"
        }
        .to_owned(),
        0x28 => if language == Language::Chinese {
            "下"
        } else {
            "down"
        }
        .to_owned(),
        0x2e => if language == Language::Chinese {
            "删除"
        } else {
            "delete"
        }
        .to_owned(),
        0x10 => "shift".to_owned(),
        0x11 => "ctrl".to_owned(),
        0x12 => "alt".to_owned(),
        0x70..=0x87 => format!("F{}", virtual_key - 0x6f),
        value if (0x30..=0x39).contains(&value) || (0x41..=0x5a).contains(&value) => {
            char::from_u32(value).unwrap_or('?').to_string()
        }
        value => format!("vk_{value:02x}"),
    }
}

pub unsafe fn handle_message(
    hwnd: Hwnd,
    message: u32,
    wparam: Wparam,
    lparam: Lparam,
) -> Option<win32::Lresult> {
    let app = state_mut()?;
    match message {
        win32::WM_PAINT => {
            let mut paint = std::mem::zeroed::<win32::PaintStruct>();
            let hdc = win32::begin_paint(hwnd, &mut paint);
            let mut client = Rect::default();
            win32::get_client_rect(hwnd, &mut client);
            let width = client.width().max(1);
            let height = client.height().max(1);
            let memory = win32::create_compatible_dc(hdc);
            let bitmap = win32::create_compatible_bitmap(hdc, width, height);
            if !memory.is_null() && !bitmap.is_null() {
                let old = win32::select_object(memory, bitmap);
                app.render(memory, width, height);
                win32::bit_blt(hdc, 0, 0, width, height, memory, 0, 0, win32::SRCCOPY);
                win32::select_object(memory, old);
                win32::delete_object(bitmap);
                win32::delete_dc(memory);
            } else {
                app.render(hdc, width, height);
            }
            win32::end_paint(hwnd, &paint);
            Some(0)
        }
        win32::WM_ERASEBKGND => Some(1),
        win32::WM_TIMER => {
            if wparam == TIMER_ID && app.tick() {
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            }
            Some(0)
        }
        win32::WM_MOUSEMOVE => {
            if app.on_mouse_move(low_word(lparam)) {
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            }
            Some(0)
        }
        win32::WM_LBUTTONDOWN => {
            app.on_mouse_down(hwnd, low_word(lparam), high_word(lparam));
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            Some(0)
        }
        win32::WM_LBUTTONUP => {
            app.on_mouse_up();
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            Some(0)
        }
        win32::WM_KEYDOWN => {
            if wparam as u32 == win32::VK_F2 && app.editing_key.is_none() {
                app.language = app.language.toggle();
                app.language_dropdown_open = false;
                app.save_file();
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
                return Some(0);
            }
            app.on_key(wparam as u32);
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            Some(0)
        }
        win32::WM_HOTKEY => {
            if wparam as i32 == STOP_HOTKEY_ID {
                app.stop_bot(hwnd, "Stopped by native global hotkey.");
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            }
            Some(0)
        }
        win32::WM_MOUSEWHEEL if app.advanced && app.process_dropdown_open => {
            let delta = ((wparam >> 16) & 0xffff) as u16 as i16;
            let max_scroll = app.process_options.len().saturating_sub(5);
            if delta < 0 {
                app.process_scroll = (app.process_scroll + 1).min(max_scroll);
            } else {
                app.process_scroll = app.process_scroll.saturating_sub(1);
            }
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            Some(0)
        }
        _ => None,
    }
}

pub unsafe fn notify_zone_selected() {
    if let Some(app) = state_mut() {
        let left = OVERLAY_START_X
            .load(Ordering::SeqCst)
            .min(OVERLAY_CURRENT_X.load(Ordering::SeqCst));
        let top = OVERLAY_START_Y
            .load(Ordering::SeqCst)
            .min(OVERLAY_CURRENT_Y.load(Ordering::SeqCst));
        let right = OVERLAY_START_X
            .load(Ordering::SeqCst)
            .max(OVERLAY_CURRENT_X.load(Ordering::SeqCst));
        let bottom = OVERLAY_START_Y
            .load(Ordering::SeqCst)
            .max(OVERLAY_CURRENT_Y.load(Ordering::SeqCst));
        app.set_zone(
            ZoneKind::Fishing,
            ScreenRect {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            },
        );
    }
}

fn low_word(value: Lparam) -> i32 {
    (value as u32 & 0xffff) as i16 as i32
}

fn high_word(value: Lparam) -> i32 {
    ((value as u32 >> 16) & 0xffff) as i16 as i32
}

fn sanitize_setting(value: &str) -> String {
    value.replace(['\r', '\n'], " ")
}

fn enumerate_window_targets() -> Vec<WindowTarget> {
    unsafe {
        let mut windows = Vec::<WindowTarget>::new();
        win32::enum_windows(
            Some(enum_window_callback),
            &mut windows as *mut Vec<WindowTarget> as Lparam,
        );
        windows.sort_by(|left, right| {
            left.process
                .to_ascii_lowercase()
                .cmp(&right.process.to_ascii_lowercase())
                .then_with(|| left.title.cmp(&right.title))
        });
        windows
    }
}

unsafe extern "system" fn enum_window_callback(hwnd: Hwnd, lparam: Lparam) -> i32 {
    if win32::is_window_visible(hwnd) == 0 {
        return 1;
    }
    let title_length = win32::get_window_text_length_w(hwnd);
    if title_length <= 0 {
        return 1;
    }
    let mut title_buffer = vec![0_u16; title_length as usize + 1];
    let copied =
        win32::get_window_text_w(hwnd, title_buffer.as_mut_ptr(), title_buffer.len() as i32);
    if copied <= 0 {
        return 1;
    }
    let title = String::from_utf16_lossy(&title_buffer[..copied as usize])
        .trim()
        .to_owned();
    if title.is_empty() {
        return 1;
    }
    let mut process_id = 0_u32;
    win32::get_window_thread_process_id(hwnd, &mut process_id);
    if process_id == 0 || process_id == win32::get_current_process_id() {
        return 1;
    }
    let process_path = process_path(process_id);
    let process = Path::new(&process_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&process_path)
        .to_owned();
    if process.eq_ignore_ascii_case("autofish-native.exe") {
        return 1;
    }
    let windows = &mut *(lparam as *mut Vec<WindowTarget>);
    if !windows
        .iter()
        .any(|window| window.pid == process_id && window.title == title)
    {
        windows.push(WindowTarget {
            hwnd,
            pid: process_id,
            title,
            process,
        });
    }
    1
}

unsafe fn process_path(process_id: u32) -> String {
    let process = win32::open_process(win32::PROCESS_QUERY_LIMITED_INFORMATION, 0, process_id);
    if process.is_null() {
        return String::new();
    }
    let mut buffer = vec![0_u16; 1024];
    let mut size = buffer.len() as u32;
    let result = win32::query_full_process_image_name_w(process, 0, buffer.as_mut_ptr(), &mut size);
    win32::close_handle(process);
    if result == 0 || size == 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..size as usize])
}

unsafe fn show_zone_overlay(_main_hwnd: Hwnd) {
    let language = state_mut().map(|state| state.language).unwrap_or_default();
    let class = win32::wide("AutoFishNativeOverlay");
    let instance = win32::get_module_handle_w(std::ptr::null());
    let cursor = win32::load_cursor_w(std::ptr::null_mut(), win32::IDC_CROSS as *const u16);
    let class_struct = win32::WndClassW {
        style: win32::CS_HREDRAW | win32::CS_VREDRAW,
        wnd_proc: Some(overlay_proc),
        cls_extra: 0,
        wnd_extra: 0,
        instance,
        icon: std::ptr::null_mut(),
        cursor,
        background: std::ptr::null_mut(),
        menu_name: std::ptr::null(),
        class_name: class.as_ptr(),
    };
    win32::register_class_w(&class_struct);
    let width = win32::get_system_metrics(win32::SM_CXSCREEN);
    let height = win32::get_system_metrics(win32::SM_CYSCREEN);
    let title = win32::wide(tr(language, Text::SelectZoneTitle));
    let overlay = win32::create_window_ex_w(
        win32::WS_EX_TOPMOST | win32::WS_EX_TOOLWINDOW | win32::WS_EX_LAYERED,
        class.as_ptr(),
        title.as_ptr(),
        win32::WS_POPUP | win32::WS_VISIBLE,
        0,
        0,
        width,
        height,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        instance,
        std::ptr::null_mut(),
    );
    if !overlay.is_null() {
        win32::set_layered_window_attributes(overlay, 0, 105, win32::LWA_ALPHA);
        win32::show_window(overlay, win32::SW_SHOW);
        win32::set_foreground_window(overlay);
        win32::set_focus(overlay);
        win32::update_window(overlay);
    }
}

unsafe extern "system" fn overlay_proc(
    hwnd: Hwnd,
    message: u32,
    wparam: Wparam,
    lparam: Lparam,
) -> win32::Lresult {
    match message {
        win32::WM_LBUTTONDOWN => {
            let x = low_word(lparam);
            let y = high_word(lparam);
            OVERLAY_START_X.store(x, Ordering::SeqCst);
            OVERLAY_START_Y.store(y, Ordering::SeqCst);
            OVERLAY_CURRENT_X.store(x, Ordering::SeqCst);
            OVERLAY_CURRENT_Y.store(y, Ordering::SeqCst);
            OVERLAY_DRAGGING.store(true, Ordering::SeqCst);
            win32::set_capture(hwnd);
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            0
        }
        win32::WM_MOUSEMOVE => {
            if OVERLAY_DRAGGING.load(Ordering::SeqCst) {
                OVERLAY_CURRENT_X.store(low_word(lparam), Ordering::SeqCst);
                OVERLAY_CURRENT_Y.store(high_word(lparam), Ordering::SeqCst);
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        win32::WM_LBUTTONUP => {
            if !OVERLAY_DRAGGING.swap(false, Ordering::SeqCst) {
                return 0;
            }
            OVERLAY_CURRENT_X.store(low_word(lparam), Ordering::SeqCst);
            OVERLAY_CURRENT_Y.store(high_word(lparam), Ordering::SeqCst);
            win32::release_capture();
            let mut point = win32::Point {
                x: OVERLAY_START_X.load(Ordering::SeqCst),
                y: OVERLAY_START_Y.load(Ordering::SeqCst),
            };
            win32::client_to_screen(hwnd, &mut point);
            OVERLAY_START_X.store(point.x, Ordering::SeqCst);
            OVERLAY_START_Y.store(point.y, Ordering::SeqCst);
            let mut end = win32::Point {
                x: OVERLAY_CURRENT_X.load(Ordering::SeqCst),
                y: OVERLAY_CURRENT_Y.load(Ordering::SeqCst),
            };
            win32::client_to_screen(hwnd, &mut end);
            OVERLAY_CURRENT_X.store(end.x, Ordering::SeqCst);
            OVERLAY_CURRENT_Y.store(end.y, Ordering::SeqCst);
            notify_zone_selected();
            win32::destroy_window(hwnd);
            0
        }
        win32::WM_KEYDOWN if wparam as u32 == win32::VK_ESCAPE => {
            win32::destroy_window(hwnd);
            0
        }
        win32::WM_PAINT => {
            let mut paint = std::mem::zeroed::<win32::PaintStruct>();
            let hdc = win32::begin_paint(hwnd, &mut paint);
            let mut client = Rect::default();
            win32::get_client_rect(hwnd, &mut client);
            win32::fill(hdc, client, win32::rgb(10, 10, 12));
            let left = OVERLAY_START_X
                .load(Ordering::SeqCst)
                .min(OVERLAY_CURRENT_X.load(Ordering::SeqCst));
            let top = OVERLAY_START_Y
                .load(Ordering::SeqCst)
                .min(OVERLAY_CURRENT_Y.load(Ordering::SeqCst));
            let right = OVERLAY_START_X
                .load(Ordering::SeqCst)
                .max(OVERLAY_CURRENT_X.load(Ordering::SeqCst));
            let bottom = OVERLAY_START_Y
                .load(Ordering::SeqCst)
                .max(OVERLAY_CURRENT_Y.load(Ordering::SeqCst));
            outline(hdc, Rect::new(left, top, right, bottom), ACCENT_HOT, 3);
            win32::draw_text(
                hdc,
                tr(
                    state_mut().map(|state| state.language).unwrap_or_default(),
                    Text::SelectZoneInstruction,
                ),
                Rect::new(0, 16, client.right, 52),
                15,
                700,
                WHITE,
                win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
            );
            win32::end_paint(hwnd, &paint);
            0
        }
        _ => win32::def_window_proc_w(hwnd, message, wparam, lparam),
    }
}

unsafe fn outline(hdc: Hdc, rect: Rect, color: u32, thickness: i32) {
    win32::fill(
        hdc,
        Rect::new(rect.left, rect.top, rect.right, rect.top + thickness),
        color,
    );
    win32::fill(
        hdc,
        Rect::new(rect.left, rect.bottom - thickness, rect.right, rect.bottom),
        color,
    );
    win32::fill(
        hdc,
        Rect::new(rect.left, rect.top, rect.left + thickness, rect.bottom),
        color,
    );
    win32::fill(
        hdc,
        Rect::new(rect.right - thickness, rect.top, rect.right, rect.bottom),
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::{format_zone, key_name, parse_zone, Language};
    use crate::capture::ScreenRect;

    #[test]
    fn zone_round_trips() {
        let zone = ScreenRect {
            x: 10,
            y: 20,
            width: 300,
            height: 150,
        };
        assert_eq!(format_zone(Some(zone)), "10,20,300,150");
        let parsed = parse_zone("10,20,300,150").expect("zone");
        assert_eq!(
            (parsed.x, parsed.y, parsed.width, parsed.height),
            (10, 20, 300, 150)
        );
    }

    #[test]
    fn key_names_are_native() {
        assert_eq!(key_name(Language::English, 0x31), "1");
        assert_eq!(key_name(Language::English, 0x2e), "delete");
        assert_eq!(key_name(Language::Chinese, 0x2e), "删除");
        assert_eq!(key_name(Language::English, 0x70), "F1");
    }
}
