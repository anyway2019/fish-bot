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
const OVERLAY_ACTION_WIDTH: i32 = 104;
const OVERLAY_ACTION_HEIGHT: i32 = 40;
const OVERLAY_ACTION_GAP: i32 = 10;
const OVERLAY_SCREEN_MARGIN: i32 = 12;
const FOCUS_RETRY_MS: u64 = 750;
const INITIAL_CAST_DELAY_MS: u64 = 700;
const CAST_STAGGER_MS: u64 = 900;
const OVERLAY_RESULT_TIMER_ID: usize = 2;
const OVERLAY_ACTION_NONE: i32 = 0;
const OVERLAY_ACTION_CONFIRM: i32 = 1;
const OVERLAY_ACTION_CANCEL: i32 = 2;
const OVERLAY_RESULT_NONE: i32 = 0;
const OVERLAY_RESULT_SAVED: i32 = 1;
const OVERLAY_RESULT_CANCELLED: i32 = 2;

#[derive(Clone, Copy)]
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
static OVERLAY_MOUSE_X: AtomicI32 = AtomicI32::new(-1);
static OVERLAY_MOUSE_Y: AtomicI32 = AtomicI32::new(-1);
static OVERLAY_DRAGGING: AtomicBool = AtomicBool::new(false);
static OVERLAY_SELECTION_READY: AtomicBool = AtomicBool::new(false);
static OVERLAY_SELECTION_ERROR: AtomicBool = AtomicBool::new(false);
static OVERLAY_PRESSED_ACTION: AtomicI32 = AtomicI32::new(OVERLAY_ACTION_NONE);
static OVERLAY_RESULT: AtomicI32 = AtomicI32::new(OVERLAY_RESULT_NONE);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZoneWindowMatch {
    None,
    Unique(usize),
    Ambiguous,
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

#[derive(Clone, Copy, Debug)]
struct RelativeZone {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[derive(Clone)]
struct WindowBot {
    target: WindowTarget,
    zone: RelativeZone,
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
    focus_retry_at: Option<Instant>,
    active: bool,
}

pub struct AppState {
    game_index: usize,
    fishing_key: u32,
    stop_key: u32,
    fishing_zone: Option<RelativeZone>,
    advanced: bool,
    editing_key: Option<KeyField>,
    running: bool,
    rng: u64,
    selected_targets: Vec<WindowTarget>,
    target_zones: Vec<Option<RelativeZone>>,
    saved_target_zones: Vec<(WindowTarget, RelativeZone)>,
    zone_target_index: usize,
    window_bots: Vec<WindowBot>,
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

impl WindowBot {
    fn new(
        target: WindowTarget,
        zone: RelativeZone,
        now: Instant,
        rng: &mut u64,
        start_delay_ms: u64,
    ) -> Self {
        Self {
            target,
            zone,
            cast_pending: false,
            cast_started: None,
            next_cast: Some(now + Duration::from_millis(start_delay_ms)),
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
            next_random_sleep: Some(
                now + Duration::from_millis(random_range(rng, 60_000, 180_000)),
            ),
            focus_retry_at: None,
            active: true,
        }
    }

    fn screen_zone(&self, relative: RelativeZone) -> Option<ScreenRect> {
        unsafe {
            if win32::is_window(self.target.hwnd) == 0 {
                return None;
            }
            let mut client = Rect::default();
            if win32::get_client_rect(self.target.hwnd, &mut client) == 0 {
                return None;
            }
            let mut origin = win32::Point { x: 0, y: 0 };
            if win32::client_to_screen(self.target.hwnd, &mut origin) == 0 {
                return None;
            }
            let width = client.width().max(1);
            let height = client.height().max(1);
            let x = origin.x + (relative.x * width as f32).round() as i32;
            let y = origin.y + (relative.y * height as f32).round() as i32;
            let w = (relative.width * width as f32).round() as i32;
            let h = (relative.height * height as f32).round() as i32;
            if w < 8 || h < 8 {
                return None;
            }
            Some(ScreenRect {
                x,
                y,
                width: w,
                height: h,
            })
        }
    }

    fn focus(&mut self, now: Instant, logs: &mut Vec<String>) -> bool {
        if self.focus_retry_at.is_some_and(|retry_at| now < retry_at) {
            return false;
        }
        for _ in 0..3 {
            if unsafe { win32::activate_window(self.target.hwnd) } {
                self.focus_retry_at = None;
                std::thread::sleep(Duration::from_millis(35));
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        self.focus_retry_at = Some(now + Duration::from_millis(FOCUS_RETRY_MS));
        add_bot_log(
            logs,
            &self.target,
            "Could not activate window; input retry scheduled.",
        );
        false
    }

    fn tick(
        &mut self,
        profile: GameProfile,
        fishing_key: u32,
        rng: &mut u64,
        logs: &mut Vec<String>,
    ) -> bool {
        if !self.active {
            return false;
        }
        unsafe {
            if win32::is_window(self.target.hwnd) == 0 {
                self.active = false;
                add_bot_log(logs, &self.target, "Window closed; bot stopped.");
                return true;
            }
        }
        let now = Instant::now();
        if let Some(until) = self.pause_until {
            if now < until {
                return false;
            }
            self.pause_until = None;
            add_bot_log(logs, &self.target, "Random sleep finished.");
            return true;
        }
        let Some(zone) = self.screen_zone(self.zone) else {
            self.active = false;
            add_bot_log(logs, &self.target, "Cannot calculate Fishing Zone.");
            return true;
        };

        if self.bite_detected_at.is_none()
            && self.loot_close_at.is_none()
            && !self.cast_pending
            && self
                .next_random_sleep
                .is_some_and(|deadline| now >= deadline)
        {
            let duration = random_range(rng, 1_000, 15_000);
            self.pause_until = Some(now + Duration::from_millis(duration));
            self.next_random_sleep =
                Some(now + Duration::from_millis(random_range(rng, 60_000, 180_000)));
            add_bot_log(
                logs,
                &self.target,
                &format!("Random sleep {:.1}s.", duration as f64 / 1000.0),
            );
            return true;
        }

        if let Some(started) = self.bite_detected_at {
            let elapsed = now.duration_since(started);
            if elapsed < Duration::from_millis(BITE_CONFIRM_DELAY_MS) {
                return false;
            }
            let Some((x, y)) = self.bobber_point else {
                self.bite_detected_at = None;
                self.bite_streak = 0;
                return true;
            };
            if !self.focus(now, logs) {
                return true;
            }
            input::right_click_at(x, y, profile.shift_click);
            add_bot_log(
                logs,
                &self.target,
                &format!("Right-click collected fish at {x},{y}."),
            );
            self.bobber_point = None;
            self.previous_patch = None;
            self.pixel_match_max = 0.0;
            self.bobber_locked_at = None;
            self.bite_detected_at = None;
            self.bite_streak = 0;
            self.bobber_local_point = None;
            self.bobber_motion_max = 0;
            self.loot_close_at = Some(now + Duration::from_millis(profile.close_loot_delay_ms));
            self.cast_pending = false;
            self.next_cast = None;
            return true;
        }

        if let Some(close_at) = self.loot_close_at {
            if now < close_at {
                return false;
            }
            self.loot_close_at = None;
            self.next_cast = Some(now + Duration::from_millis(random_range(rng, 150, 400)));
            add_bot_log(logs, &self.target, "Catch delay complete; recasting.");
            return true;
        }

        if self.next_cast.is_some_and(|deadline| now >= deadline) {
            if !self.focus(now, logs) {
                return true;
            }
            input::press_key(fishing_key);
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
            add_bot_log(logs, &self.target, "Casting...");
        }

        if self.cast_started.is_some_and(|started| {
            now.duration_since(started) > Duration::from_secs(profile.max_fish_time_secs)
        }) {
            self.cast_pending = false;
            self.cast_started = None;
            self.next_capture = None;
            self.bobber_point = None;
            self.previous_patch = None;
            self.bobber_locked_at = None;
            self.bite_detected_at = None;
            self.bite_streak = 0;
            self.next_cast = Some(now + Duration::from_millis(random_range(rng, 500, 5_000)));
            add_bot_log(logs, &self.target, "Fish check timed out; recasting.");
            return true;
        }

        if self.next_capture.is_some_and(|deadline| now >= deadline) {
            if self.bobber_point.is_none() {
                if let Some(image) = capture(zone) {
                    if let Some(point) = find_bobber(&image, "red") {
                        let absolute_x = zone.x + point.x;
                        let absolute_y = zone.y + point.y;
                        let patch_zone = ScreenRect {
                            x: (absolute_x - 25).max(zone.x),
                            y: (absolute_y - 25).max(zone.y),
                            width: 50.min(zone.x + zone.width - absolute_x),
                            height: 50.min(zone.y + zone.height - absolute_y),
                        };
                        self.previous_patch = capture(patch_zone);
                        self.bobber_local_point = self
                            .previous_patch
                            .as_ref()
                            .and_then(|image| find_bobber(image, "red"))
                            .map(|found| (found.x, found.y));
                        self.pixel_match_max = 0.0;
                        self.bobber_motion_max = 0;
                        self.bobber_locked_at = Some(now);
                        self.bobber_point = Some((absolute_x, absolute_y));
                        self.next_capture = Some(now + Duration::from_millis(85));
                        add_bot_log(
                            logs,
                            &self.target,
                            &format!("Bobber locked at {absolute_x},{absolute_y}."),
                        );
                    } else if self.failed_find(now, rng, logs) {
                        return true;
                    }
                } else if self.failed_find(now, rng, logs) {
                    return true;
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
                        find_bobber(&current, "red").map(|found| (found.x, found.y));
                    let motion = match (self.bobber_local_point, current_local) {
                        (Some(old), Some(new)) => (old.1 - new.1).abs(),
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
                        self.bobber_motion_max = self.bobber_motion_max.max(motion);
                        self.bite_streak = 0;
                    } else {
                        let change_trigger =
                            self.pixel_match_max + (self.pixel_match_max * 0.25) + 0.002;
                        if change > change_trigger || motion > self.bobber_motion_max + 2 {
                            self.bite_streak = self.bite_streak.saturating_add(1);
                            if self.bite_streak >= BITE_CONFIRM_FRAMES {
                                self.bite_detected_at = Some(now);
                                add_bot_log(
                                    logs,
                                    &self.target,
                                    "Bite confirmed; waiting 1.0s before right-click.",
                                );
                            }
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
                }
            }
            self.next_capture = Some(now + Duration::from_millis(85));
        }
        true
    }

    fn failed_find(&mut self, now: Instant, rng: &mut u64, logs: &mut Vec<String>) -> bool {
        self.find_attempts = self.find_attempts.saturating_add(1);
        if self.find_attempts >= MAX_FIND_ATTEMPTS {
            self.find_attempts = 0;
            self.cast_pending = false;
            self.cast_started = None;
            self.next_capture = None;
            self.next_cast = Some(now + Duration::from_millis(random_range(rng, 500, 5_000)));
            add_bot_log(logs, &self.target, "Bobber not found; recasting.");
            true
        } else {
            self.next_capture = Some(now + Duration::from_millis(250));
            false
        }
    }
}

fn random_range(rng: &mut u64, min: u64, max: u64) -> u64 {
    *rng = rng
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    min + *rng % (max.saturating_sub(min) + 1)
}

fn add_bot_log(logs: &mut Vec<String>, target: &WindowTarget, message: &str) {
    logs.push(format!("{} [{}]: {}", target.process, target.pid, message));
    if logs.len() > 8 {
        logs.remove(0);
    }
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
            selected_targets: Vec::new(),
            target_zones: Vec::new(),
            saved_target_zones: Vec::new(),
            zone_target_index: 0,
            window_bots: Vec::new(),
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
                "zone_rel" => self.fishing_zone = parse_relative_zone(value),
                "target" => {
                    if let Some((target, Some(zone))) = parse_target_setting(value) {
                        upsert_target_zone(&mut self.saved_target_zones, target, zone);
                    }
                }
                "target_pid" => self.target_pid = value.parse().ok(),
                "target_title" => self.target_title = value.to_owned(),
                "target_process" => self.target_process = value.to_owned(),
                "language" => self.language = Language::from_code(value),
                _ => {}
            }
        }
        if self.saved_target_zones.is_empty() {
            if let (Some(pid), Some(zone)) = (self.target_pid, self.fishing_zone) {
                upsert_target_zone(
                    &mut self.saved_target_zones,
                    WindowTarget {
                        hwnd: std::ptr::null_mut(),
                        pid,
                        title: self.target_title.clone(),
                        process: self.target_process.clone(),
                    },
                    zone,
                );
            }
        }
        self.clear_target_selection();
    }

    pub fn save_file(&self) {
        let Some(path) = Self::settings_path() else {
            return;
        };
        let mut content = format!(
            "game={}\nfishing_key={}\nstop_key={}\nzone_rel={}\nlanguage={}\n",
            self.game_index,
            self.fishing_key,
            self.stop_key,
            format_relative_zone(self.fishing_zone),
            self.language.code(),
        );
        let mut persisted_targets = self.saved_target_zones.clone();
        for (target, zone) in self
            .selected_targets
            .iter()
            .cloned()
            .zip(self.target_zones.iter().copied())
        {
            if let Some(zone) = zone {
                upsert_target_zone(&mut persisted_targets, target, zone);
            }
        }
        for (target, zone) in persisted_targets {
            content.push_str(&format!(
                "target={}\n",
                format_target_setting(&target, Some(zone))
            ));
        }
        let _ = fs::write(path, content);
    }

    fn add_log(&mut self, message: impl Into<String>) {
        self.log.push(message.into());
        if self.log.len() > 6 {
            self.log.remove(0);
        }
    }

    fn resolve_selected_targets(&mut self) -> bool {
        let available = enumerate_window_targets();
        let desired = self.selected_targets.clone();
        let previous_zones = self.target_zones.clone();
        let mut resolved = Vec::<WindowTarget>::new();
        let mut resolved_zones = Vec::<Option<RelativeZone>>::new();
        for (index, requested) in desired.into_iter().enumerate() {
            let found = available.iter().find(|candidate| {
                candidate.pid == requested.pid
                    && (requested.title.is_empty() || candidate.title == requested.title)
            });
            if let Some(target) = found {
                if !resolved
                    .iter()
                    .any(|item: &WindowTarget| item.pid == target.pid && item.title == target.title)
                {
                    resolved.push(target.clone());
                    resolved_zones.push(previous_zones.get(index).copied().flatten());
                }
            }
        }
        if resolved.is_empty() {
            return false;
        }
        self.selected_targets = resolved;
        self.target_zones = resolved_zones;
        self.zone_target_index = self
            .zone_target_index
            .min(self.selected_targets.len().saturating_sub(1));
        self.sync_primary_target();
        self.save_file();
        true
    }

    fn clear_target_selection(&mut self) {
        self.selected_targets.clear();
        self.target_zones.clear();
        self.zone_target_index = 0;
        self.target_hwnd = std::ptr::null_mut();
        self.target_pid = None;
        self.target_title.clear();
        self.target_process.clear();
        self.fishing_zone = None;
    }

    fn sync_primary_target(&mut self) {
        if let Some(target) = self.selected_targets.get(self.zone_target_index) {
            self.target_hwnd = target.hwnd;
            self.target_pid = Some(target.pid);
            self.target_title = target.title.clone();
            self.target_process = target.process.clone();
            self.fishing_zone = self
                .target_zones
                .get(self.zone_target_index)
                .copied()
                .flatten();
        } else {
            self.target_hwnd = std::ptr::null_mut();
            self.target_pid = None;
            self.target_title.clear();
            self.target_process.clear();
            self.fishing_zone = None;
        }
    }

    fn target_summary(&self) -> String {
        match self.selected_targets.len() {
            0 => tr(self.language, Text::NoGameWindow).to_owned(),
            1 => {
                let target = &self.selected_targets[0];
                format!("{}  [PID {}]", target.process, target.pid)
            }
            count if self.language == Language::Chinese => format!("已选择 {count} 个游戏窗口"),
            count => format!("{count} game windows selected"),
        }
    }

    fn configured_zone_count(&self) -> usize {
        self.target_zones
            .iter()
            .filter(|zone| zone.is_some())
            .count()
    }

    fn toggle_running(&mut self, hwnd: Hwnd) {
        if self.running {
            self.stop_bot(hwnd, "Stopped by user.");
            return;
        }
        if !self.resolve_selected_targets() {
            self.add_log("Choose one or more game windows first.");
            return;
        }
        let configured_zones = self.configured_zone_count();
        if configured_zones < self.selected_targets.len() {
            self.add_log(format!(
                "Set all Fishing Zones before starting: {}/{} configured.",
                configured_zones,
                self.selected_targets.len()
            ));
            return;
        }
        let now = Instant::now();
        let mut rng = self.rng;
        self.window_bots.clear();
        for (index, (target, zone)) in self
            .selected_targets
            .iter()
            .cloned()
            .zip(self.target_zones.iter().copied())
            .enumerate()
        {
            if let Some(zone) = zone {
                self.window_bots.push(WindowBot::new(
                    target,
                    zone,
                    now,
                    &mut rng,
                    INITIAL_CAST_DELAY_MS + index as u64 * CAST_STAGGER_MS,
                ));
            }
        }
        self.rng = rng;
        self.running = true;
        unsafe {
            win32::register_hot_key(hwnd, STOP_HOTKEY_ID, 0, self.stop_key);
        }
        self.add_log(format!(
            "Started {} game window{} with serialized focus switching.",
            self.window_bots.len(),
            if self.window_bots.len() == 1 { "" } else { "s" }
        ));
    }

    fn stop_bot(&mut self, hwnd: Hwnd, message: &str) {
        self.running = false;
        for bot in &mut self.window_bots {
            bot.active = false;
        }
        self.window_bots.clear();
        unsafe {
            win32::unregister_hot_key(hwnd, STOP_HOTKEY_ID);
        }
        self.add_log(message);
    }

    fn tick(&mut self) -> bool {
        if !self.running {
            return false;
        }
        let profile = *self.game_profile();
        let fishing_key = self.fishing_key;
        let mut changed = false;
        let mut rng = self.rng;
        for bot in &mut self.window_bots {
            changed |= bot.tick(profile, fishing_key, &mut rng, &mut self.log);
        }
        self.rng = rng;
        if self.window_bots.iter().all(|bot| !bot.active) {
            self.running = false;
            self.window_bots.clear();
            self.add_log("All game windows stopped.");
            changed = true;
        }
        changed
    }

    fn toggle_target(&mut self, target: WindowTarget) {
        if let Some(index) = self
            .selected_targets
            .iter()
            .position(|current| current.pid == target.pid && current.title == target.title)
        {
            self.selected_targets.remove(index);
            if index < self.target_zones.len() {
                self.target_zones.remove(index);
            }
            self.zone_target_index = self
                .zone_target_index
                .min(self.selected_targets.len().saturating_sub(1));
        } else {
            let zone = cached_target_zone(&self.saved_target_zones, &target);
            self.selected_targets.push(target);
            self.target_zones.push(zone);
            self.zone_target_index = self.selected_targets.len() - 1;
        }
        self.sync_primary_target();
        self.save_file();
    }
    fn set_zone(&mut self, kind: ZoneKind, zone: ScreenRect) -> bool {
        if zone.width < 20 || zone.height < 20 {
            self.add_log("Zone selection was too small.");
            return false;
        }
        let ZoneKind::Fishing = kind;
        if !self.resolve_selected_targets() {
            self.add_log("Select at least one game window before setting the zone.");
            return false;
        }

        let center_x = zone.x + zone.width / 2;
        let center_y = zone.y + zone.height / 2;
        let clients = self
            .selected_targets
            .iter()
            .map(target_client_screen_rect)
            .collect::<Vec<_>>();
        let target_index = match match_zone_window(&clients, center_x, center_y) {
            ZoneWindowMatch::Unique(index) => index,
            ZoneWindowMatch::None => {
                self.add_log("Fishing Zone must be inside a selected game window.");
                return false;
            }
            ZoneWindowMatch::Ambiguous => {
                self.add_log("Fishing Zone overlaps multiple selected windows; drag again.");
                return false;
            }
        };
        let client = clients[target_index].expect("matched client rect");
        let target = self.selected_targets[target_index].clone();
        let x = ((zone.x - client.x) as f32 / client.width.max(1) as f32).clamp(0.0, 1.0);
        let y = ((zone.y - client.y) as f32 / client.height.max(1) as f32).clamp(0.0, 1.0);
        let relative = RelativeZone {
            x,
            y,
            width: (zone.width as f32 / client.width.max(1) as f32).clamp(0.0, 1.0 - x),
            height: (zone.height as f32 / client.height.max(1) as f32).clamp(0.0, 1.0 - y),
        };
        if self.target_zones.len() < self.selected_targets.len() {
            self.target_zones.resize(self.selected_targets.len(), None);
        }
        self.target_zones[target_index] = Some(relative);
        self.zone_target_index = target_index;
        self.sync_primary_target();
        upsert_target_zone(&mut self.saved_target_zones, target, relative);
        self.add_log(format!(
            "Fishing Zone auto-bound to {} [{}]: {:.1}% x {:.1}% at {:.1}%,{:.1}%.",
            self.target_process,
            self.target_pid.unwrap_or_default(),
            relative.width * 100.0,
            relative.height * 100.0,
            relative.x * 100.0,
            relative.y * 100.0
        ));
        self.save_file();
        true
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
                        self.toggle_target(target);
                        self.add_log(format!(
                            "Target toggled: {} [PID {}].",
                            self.target_title,
                            self.target_pid.unwrap_or_default()
                        ));
                    } else {
                        self.process_dropdown_open = false;
                    }
                } else {
                    self.process_dropdown_open = false;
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
        let target_text = self.target_summary();
        win32::draw_text(
            hdc,
            &target_text,
            Rect::new(24, 116, 210, 146),
            10,
            600,
            if self.selected_targets.is_empty() {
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
        let configured_zones = self.configured_zone_count();
        let zone_text = if self.selected_targets.is_empty() {
            tr(self.language, Text::NotSet).to_owned()
        } else {
            format!(
                "{}  {}/{}",
                tr(self.language, Text::ZonesSet),
                configured_zones,
                self.selected_targets.len()
            )
        };
        win32::draw_text(
            hdc,
            &zone_text,
            Rect::new(24, 212, 210, 244),
            10,
            600,
            if !self.selected_targets.is_empty() && configured_zones == self.selected_targets.len()
            {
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
        } else if self.selected_targets.is_empty() {
            (tr(self.language, Text::SelectGameWindow), ACCENT)
        } else if configured_zones < self.selected_targets.len() {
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
        let selected = if self.selected_targets.is_empty() {
            tr(self.language, Text::SelectOneProcess).to_owned()
        } else {
            self.target_summary()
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
            if self.selected_targets.is_empty() {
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
                    let is_selected = self.selected_targets.iter().any(|selected| {
                        selected.pid == window.pid && selected.title == window.title
                    });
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
        if !self.selected_targets.is_empty() {
            let window_list = self
                .selected_targets
                .iter()
                .map(|target| target.process.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            win32::draw_text(
                hdc,
                &format!("{} {}", tr(self.language, Text::Window), window_list),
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

fn target_client_screen_rect(target: &WindowTarget) -> Option<ScreenRect> {
    unsafe {
        if win32::is_window(target.hwnd) == 0 {
            return None;
        }
        let mut client = Rect::default();
        if win32::get_client_rect(target.hwnd, &mut client) == 0 {
            return None;
        }
        let mut origin = win32::Point { x: 0, y: 0 };
        if win32::client_to_screen(target.hwnd, &mut origin) == 0 {
            return None;
        }
        Some(ScreenRect {
            x: origin.x,
            y: origin.y,
            width: client.width().max(1),
            height: client.height().max(1),
        })
    }
}

fn same_window_target(left: &WindowTarget, right: &WindowTarget) -> bool {
    left.pid == right.pid && left.title == right.title && left.process == right.process
}

fn match_zone_window(rects: &[Option<ScreenRect>], x: i32, y: i32) -> ZoneWindowMatch {
    let mut matched = None;
    for (index, rect) in rects.iter().enumerate() {
        if rect.is_some_and(|rect| rect.contains(x, y)) {
            if matched.is_some() {
                return ZoneWindowMatch::Ambiguous;
            }
            matched = Some(index);
        }
    }
    matched.map_or(ZoneWindowMatch::None, ZoneWindowMatch::Unique)
}

fn cached_target_zone(
    targets: &[(WindowTarget, RelativeZone)],
    target: &WindowTarget,
) -> Option<RelativeZone> {
    targets
        .iter()
        .find(|(saved, _)| same_window_target(saved, target))
        .map(|(_, zone)| *zone)
}

fn upsert_target_zone(
    targets: &mut Vec<(WindowTarget, RelativeZone)>,
    target: WindowTarget,
    zone: RelativeZone,
) {
    if let Some((_, saved_zone)) = targets
        .iter_mut()
        .find(|(saved, _)| same_window_target(saved, &target))
    {
        *saved_zone = zone;
    } else {
        targets.push((target, zone));
    }
}

fn parse_relative_zone(value: &str) -> Option<RelativeZone> {
    let parts = value
        .split(',')
        .filter_map(|part| part.parse::<f32>().ok())
        .collect::<Vec<_>>();
    if parts.len() != 4 {
        return None;
    }
    Some(RelativeZone {
        x: parts[0].clamp(0.0, 1.0),
        y: parts[1].clamp(0.0, 1.0),
        width: parts[2].clamp(0.0, 1.0),
        height: parts[3].clamp(0.0, 1.0),
    })
}

fn format_relative_zone(zone: Option<RelativeZone>) -> String {
    zone.map(|zone| {
        format!(
            "{:.6},{:.6},{:.6},{:.6}",
            zone.x, zone.y, zone.width, zone.height
        )
    })
    .unwrap_or_else(|| "0,0,0,0".to_owned())
}

fn format_target_setting(target: &WindowTarget, zone: Option<RelativeZone>) -> String {
    format!(
        "{}|{}|{}|{}",
        target.pid,
        sanitize_setting(&target.process).replace('|', "/"),
        sanitize_setting(&target.title).replace('|', "/"),
        format_relative_zone(zone)
    )
}

fn parse_target_setting(value: &str) -> Option<(WindowTarget, Option<RelativeZone>)> {
    let mut parts = value.splitn(4, '|');
    let pid = parts.next()?.parse::<u32>().ok()?;
    let process = parts.next()?.to_owned();
    let title = parts.next().unwrap_or_default().to_owned();
    let zone = parts.next().and_then(parse_relative_zone);
    Some((
        WindowTarget {
            hwnd: std::ptr::null_mut(),
            pid,
            title,
            process,
        },
        zone,
    ))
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

pub unsafe fn notify_zone_selected() -> bool {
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
        return app.set_zone(
            ZoneKind::Fishing,
            ScreenRect {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            },
        );
    }
    false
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
    OVERLAY_START_X.store(0, Ordering::SeqCst);
    OVERLAY_START_Y.store(0, Ordering::SeqCst);
    OVERLAY_CURRENT_X.store(0, Ordering::SeqCst);
    OVERLAY_CURRENT_Y.store(0, Ordering::SeqCst);
    OVERLAY_DRAGGING.store(false, Ordering::SeqCst);
    OVERLAY_SELECTION_READY.store(false, Ordering::SeqCst);
    OVERLAY_SELECTION_ERROR.store(false, Ordering::SeqCst);
    OVERLAY_PRESSED_ACTION.store(OVERLAY_ACTION_NONE, Ordering::SeqCst);
    OVERLAY_RESULT.store(OVERLAY_RESULT_NONE, Ordering::SeqCst);
    OVERLAY_MOUSE_X.store(-1, Ordering::SeqCst);
    OVERLAY_MOUSE_Y.store(-1, Ordering::SeqCst);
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
        win32::WM_SETCURSOR => {
            let cursor = overlay_cursor(
                OVERLAY_SELECTION_READY.load(Ordering::SeqCst)
                    || OVERLAY_RESULT.load(Ordering::SeqCst) != OVERLAY_RESULT_NONE,
            );
            win32::set_cursor(cursor);
            1
        }
        win32::WM_LBUTTONDOWN => {
            let x = low_word(lparam);
            let y = high_word(lparam);
            if OVERLAY_RESULT.load(Ordering::SeqCst) != OVERLAY_RESULT_NONE {
                return 0;
            }
            if OVERLAY_SELECTION_READY.load(Ordering::SeqCst) {
                let mut client = Rect::default();
                win32::get_client_rect(hwnd, &mut client);
                let (confirm, cancel) = overlay_action_rects(overlay_selection_rect(), client);
                if confirm.contains(x, y) {
                    OVERLAY_PRESSED_ACTION.store(OVERLAY_ACTION_CONFIRM, Ordering::SeqCst);
                } else if cancel.contains(x, y) {
                    OVERLAY_PRESSED_ACTION.store(OVERLAY_ACTION_CANCEL, Ordering::SeqCst);
                } else {
                    OVERLAY_PRESSED_ACTION.store(OVERLAY_ACTION_NONE, Ordering::SeqCst);
                }
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
                win32::update_window(hwnd);
                return 0;
            }
            OVERLAY_SELECTION_ERROR.store(false, Ordering::SeqCst);
            OVERLAY_RESULT.store(OVERLAY_RESULT_NONE, Ordering::SeqCst);
            OVERLAY_PRESSED_ACTION.store(OVERLAY_ACTION_NONE, Ordering::SeqCst);
            OVERLAY_START_X.store(x, Ordering::SeqCst);
            OVERLAY_START_Y.store(y, Ordering::SeqCst);
            OVERLAY_CURRENT_X.store(x, Ordering::SeqCst);
            OVERLAY_CURRENT_Y.store(y, Ordering::SeqCst);
            OVERLAY_DRAGGING.store(true, Ordering::SeqCst);
            win32::set_cursor(overlay_cursor(false));
            win32::set_capture(hwnd);
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            0
        }
        win32::WM_MOUSEMOVE => {
            OVERLAY_MOUSE_X.store(low_word(lparam), Ordering::SeqCst);
            OVERLAY_MOUSE_Y.store(high_word(lparam), Ordering::SeqCst);
            if OVERLAY_DRAGGING.load(Ordering::SeqCst) {
                OVERLAY_CURRENT_X.store(low_word(lparam), Ordering::SeqCst);
                OVERLAY_CURRENT_Y.store(high_word(lparam), Ordering::SeqCst);
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            } else {
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            }
            let cursor_ready = OVERLAY_SELECTION_READY.load(Ordering::SeqCst)
                || OVERLAY_RESULT.load(Ordering::SeqCst) != OVERLAY_RESULT_NONE;
            win32::set_cursor(overlay_cursor(cursor_ready));
            0
        }
        win32::WM_LBUTTONUP => {
            if OVERLAY_RESULT.load(Ordering::SeqCst) != OVERLAY_RESULT_NONE {
                return 0;
            }
            if OVERLAY_SELECTION_READY.load(Ordering::SeqCst) {
                let action = OVERLAY_PRESSED_ACTION.swap(OVERLAY_ACTION_NONE, Ordering::SeqCst);
                let x = low_word(lparam);
                let y = high_word(lparam);
                let mut client = Rect::default();
                win32::get_client_rect(hwnd, &mut client);
                let (confirm, cancel) = overlay_action_rects(overlay_selection_rect(), client);
                if action == OVERLAY_ACTION_CONFIRM && confirm.contains(x, y) {
                    if notify_zone_selected() {
                        OVERLAY_RESULT.store(OVERLAY_RESULT_SAVED, Ordering::SeqCst);
                        win32::set_timer(hwnd, OVERLAY_RESULT_TIMER_ID, 500, std::ptr::null_mut());
                    } else {
                        OVERLAY_SELECTION_READY.store(false, Ordering::SeqCst);
                        OVERLAY_SELECTION_ERROR.store(true, Ordering::SeqCst);
                        OVERLAY_START_X.store(0, Ordering::SeqCst);
                        OVERLAY_START_Y.store(0, Ordering::SeqCst);
                        OVERLAY_CURRENT_X.store(0, Ordering::SeqCst);
                        OVERLAY_CURRENT_Y.store(0, Ordering::SeqCst);
                    }
                } else if action == OVERLAY_ACTION_CANCEL && cancel.contains(x, y) {
                    OVERLAY_RESULT.store(OVERLAY_RESULT_CANCELLED, Ordering::SeqCst);
                    win32::set_timer(hwnd, OVERLAY_RESULT_TIMER_ID, 300, std::ptr::null_mut());
                }
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
                win32::update_window(hwnd);
                return 0;
            }
            if !OVERLAY_DRAGGING.swap(false, Ordering::SeqCst) {
                return 0;
            }
            win32::release_capture();
            let mut start = win32::Point {
                x: OVERLAY_START_X.load(Ordering::SeqCst),
                y: OVERLAY_START_Y.load(Ordering::SeqCst),
            };
            win32::client_to_screen(hwnd, &mut start);
            let mut end = win32::Point {
                x: low_word(lparam),
                y: high_word(lparam),
            };
            win32::client_to_screen(hwnd, &mut end);
            let left = start.x.min(end.x);
            let top = start.y.min(end.y);
            let right = start.x.max(end.x);
            let bottom = start.y.max(end.y);
            OVERLAY_START_X.store(left, Ordering::SeqCst);
            OVERLAY_START_Y.store(top, Ordering::SeqCst);
            OVERLAY_CURRENT_X.store(right, Ordering::SeqCst);
            OVERLAY_CURRENT_Y.store(bottom, Ordering::SeqCst);
            let ready = right - left >= 20 && bottom - top >= 20;
            OVERLAY_SELECTION_READY.store(ready, Ordering::SeqCst);
            if !ready {
                OVERLAY_CURRENT_X.store(left, Ordering::SeqCst);
                OVERLAY_CURRENT_Y.store(top, Ordering::SeqCst);
            }
            win32::set_cursor(overlay_cursor(ready));
            win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            0
        }
        win32::WM_TIMER if wparam == OVERLAY_RESULT_TIMER_ID => {
            win32::kill_timer(hwnd, OVERLAY_RESULT_TIMER_ID);
            win32::destroy_window(hwnd);
            0
        }
        win32::WM_KEYDOWN if wparam as u32 == win32::VK_ESCAPE => {
            if OVERLAY_RESULT.load(Ordering::SeqCst) == OVERLAY_RESULT_NONE {
                OVERLAY_RESULT.store(OVERLAY_RESULT_CANCELLED, Ordering::SeqCst);
                win32::set_timer(hwnd, OVERLAY_RESULT_TIMER_ID, 250, std::ptr::null_mut());
                win32::invalidate_rect(hwnd, std::ptr::null(), 0);
            } else {
                win32::destroy_window(hwnd);
            }
            0
        }
        win32::WM_PAINT => {
            let mut paint = std::mem::zeroed::<win32::PaintStruct>();
            let hdc = win32::begin_paint(hwnd, &mut paint);
            let mut client = Rect::default();
            win32::get_client_rect(hwnd, &mut client);
            win32::fill(hdc, client, win32::rgb(10, 10, 12));
            let result = OVERLAY_RESULT.load(Ordering::SeqCst);
            let selection = overlay_selection_rect();
            outline(
                hdc,
                selection,
                if result == OVERLAY_RESULT_SAVED {
                    GREEN
                } else {
                    ACCENT_HOT
                },
                3,
            );
            let language = state_mut().map(|state| state.language).unwrap_or_default();
            let selection_error = OVERLAY_SELECTION_ERROR.load(Ordering::SeqCst);
            win32::draw_text(
                hdc,
                tr(
                    language,
                    if result == OVERLAY_RESULT_SAVED {
                        Text::ZoneSaved
                    } else if selection_error {
                        Text::ZoneSelectionInvalid
                    } else {
                        Text::SelectZoneInstruction
                    },
                ),
                Rect::new(0, 16, client.right, 52),
                15,
                700,
                if result == OVERLAY_RESULT_SAVED {
                    GREEN
                } else if selection_error {
                    ACCENT
                } else {
                    WHITE
                },
                win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
            );
            if OVERLAY_SELECTION_READY.load(Ordering::SeqCst) {
                let (confirm, cancel) = overlay_action_rects(selection, client);
                let mouse_x = OVERLAY_MOUSE_X.load(Ordering::SeqCst);
                let mouse_y = OVERLAY_MOUSE_Y.load(Ordering::SeqCst);
                let pressed_action = OVERLAY_PRESSED_ACTION.load(Ordering::SeqCst);
                let interactions_enabled = result == OVERLAY_RESULT_NONE;
                draw_overlay_action(
                    hdc,
                    confirm,
                    tr(
                        language,
                        if result == OVERLAY_RESULT_SAVED {
                            Text::Saved
                        } else {
                            Text::Confirm
                        },
                    ),
                    true,
                    interactions_enabled && confirm.contains(mouse_x, mouse_y),
                    pressed_action == OVERLAY_ACTION_CONFIRM,
                    result == OVERLAY_RESULT_SAVED,
                );
                draw_overlay_action(
                    hdc,
                    cancel,
                    tr(
                        language,
                        if result == OVERLAY_RESULT_CANCELLED {
                            Text::Cancelled
                        } else {
                            Text::Cancel
                        },
                    ),
                    false,
                    interactions_enabled && cancel.contains(mouse_x, mouse_y),
                    pressed_action == OVERLAY_ACTION_CANCEL,
                    false,
                );
            }
            win32::end_paint(hwnd, &paint);
            0
        }
        _ => win32::def_window_proc_w(hwnd, message, wparam, lparam),
    }
}

fn overlay_selection_rect() -> Rect {
    Rect::new(
        OVERLAY_START_X
            .load(Ordering::SeqCst)
            .min(OVERLAY_CURRENT_X.load(Ordering::SeqCst)),
        OVERLAY_START_Y
            .load(Ordering::SeqCst)
            .min(OVERLAY_CURRENT_Y.load(Ordering::SeqCst)),
        OVERLAY_START_X
            .load(Ordering::SeqCst)
            .max(OVERLAY_CURRENT_X.load(Ordering::SeqCst)),
        OVERLAY_START_Y
            .load(Ordering::SeqCst)
            .max(OVERLAY_CURRENT_Y.load(Ordering::SeqCst)),
    )
}

fn overlay_cursor(ready: bool) -> win32::Hcursor {
    let cursor_id = if ready {
        win32::IDC_ARROW
    } else {
        win32::IDC_CROSS
    };
    unsafe { win32::load_cursor_w(std::ptr::null_mut(), cursor_id as *const u16) }
}

fn overlay_action_rects(selection: Rect, client: Rect) -> (Rect, Rect) {
    let total_width = OVERLAY_ACTION_WIDTH * 2 + OVERLAY_ACTION_GAP;
    let preferred_left = (selection.left + selection.right - total_width) / 2;
    let max_left = (client.right - OVERLAY_SCREEN_MARGIN - total_width).max(OVERLAY_SCREEN_MARGIN);
    let left = preferred_left.clamp(OVERLAY_SCREEN_MARGIN, max_left);

    let mut top = selection.bottom + OVERLAY_ACTION_GAP;
    if top + OVERLAY_ACTION_HEIGHT > client.bottom - OVERLAY_SCREEN_MARGIN {
        top = selection.top - OVERLAY_ACTION_GAP - OVERLAY_ACTION_HEIGHT;
    }
    let min_top = client.top + OVERLAY_SCREEN_MARGIN;
    let max_top = (client.bottom - OVERLAY_SCREEN_MARGIN - OVERLAY_ACTION_HEIGHT).max(min_top);
    let top = top.clamp(min_top, max_top);

    let confirm = Rect::new(
        left,
        top,
        left + OVERLAY_ACTION_WIDTH,
        top + OVERLAY_ACTION_HEIGHT,
    );
    let cancel = Rect::new(
        confirm.right + OVERLAY_ACTION_GAP,
        top,
        confirm.right + OVERLAY_ACTION_GAP + OVERLAY_ACTION_WIDTH,
        top + OVERLAY_ACTION_HEIGHT,
    );
    (confirm, cancel)
}

unsafe fn draw_overlay_action(
    hdc: Hdc,
    rect: Rect,
    label: &str,
    primary: bool,
    hovered: bool,
    pressed: bool,
    success: bool,
) {
    let fill = if success {
        GREEN
    } else {
        match (primary, pressed, hovered) {
            (true, true, _) => win32::rgb(205, 121, 116),
            (true, false, true) => ACCENT_HOT,
            (true, false, false) => ACCENT,
            (false, true, _) => win32::rgb(24, 23, 28),
            (false, false, true) => win32::rgb(49, 46, 54),
            (false, false, false) => FIELD,
        }
    };
    let border = if success {
        GREEN
    } else if primary {
        ACCENT_HOT
    } else if pressed {
        MUTED
    } else {
        BORDER
    };
    let text = if primary || success { BG } else { TEXT };
    let visual_rect = if pressed {
        win32::rounded_fill(hdc, rect, 8, win32::rgb(10, 10, 12), BORDER);
        Rect::new(rect.left + 2, rect.top + 2, rect.right - 2, rect.bottom - 2)
    } else {
        rect
    };
    win32::rounded_fill(hdc, visual_rect, 7, fill, border);
    let text_rect = if pressed {
        Rect::new(
            visual_rect.left,
            visual_rect.top + 1,
            visual_rect.right,
            visual_rect.bottom + 1,
        )
    } else {
        visual_rect
    };
    win32::draw_text(
        hdc,
        label,
        text_rect,
        11,
        700,
        text,
        win32::DT_CENTER | win32::DT_VCENTER | win32::DT_SINGLELINE,
    );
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
    use super::{
        cached_target_zone, format_relative_zone, format_target_setting, key_name,
        match_zone_window, overlay_action_rects, parse_relative_zone, parse_target_setting,
        upsert_target_zone, Language, RelativeZone, WindowTarget, ZoneWindowMatch,
    };
    use crate::capture::ScreenRect;
    use crate::win32::Rect;

    #[test]
    fn zone_round_trips() {
        let zone = RelativeZone {
            x: 0.1,
            y: 0.2,
            width: 0.5,
            height: 0.25,
        };
        let encoded = format_relative_zone(Some(zone));
        let parsed = parse_relative_zone(&encoded).expect("zone");
        assert!((parsed.x - zone.x).abs() < 0.00001);
        assert!((parsed.width - zone.width).abs() < 0.00001);
    }

    #[test]
    fn target_setting_round_trips() {
        let target = WindowTarget {
            hwnd: std::ptr::null_mut(),
            pid: 42,
            title: "World of Warcraft".to_owned(),
            process: "Wow.exe".to_owned(),
        };
        let zone = RelativeZone {
            x: 0.1,
            y: 0.2,
            width: 0.3,
            height: 0.4,
        };
        let parsed =
            parse_target_setting(&format_target_setting(&target, Some(zone))).expect("target");
        let parsed = parsed.0;
        assert_eq!(parsed.pid, 42);
        assert_eq!(parsed.process, "Wow.exe");
        assert_eq!(parsed.title, "World of Warcraft");
    }

    #[test]
    fn saved_target_zone_is_restored_only_for_the_same_window() {
        let target = WindowTarget {
            hwnd: std::ptr::null_mut(),
            pid: 42,
            title: "World of Warcraft".to_owned(),
            process: "Wow.exe".to_owned(),
        };
        let zone = RelativeZone {
            x: 0.1,
            y: 0.2,
            width: 0.3,
            height: 0.4,
        };
        let mut saved = Vec::new();
        upsert_target_zone(&mut saved, target.clone(), zone);

        assert_eq!(
            cached_target_zone(&saved, &target).map(|item| item.x),
            Some(0.1)
        );
        let mut other = target;
        other.pid = 43;
        assert!(cached_target_zone(&saved, &other).is_none());
    }

    #[test]
    fn key_names_are_native() {
        assert_eq!(key_name(Language::English, 0x31), "1");
        assert_eq!(key_name(Language::English, 0x2e), "delete");
        assert_eq!(key_name(Language::Chinese, 0x2e), "删除");
        assert_eq!(key_name(Language::English, 0x70), "F1");
    }

    #[test]
    fn overlay_actions_stay_within_the_screen() {
        let selection = Rect::new(100, 80, 320, 180);
        let client = Rect::new(0, 0, 800, 600);
        let (confirm, cancel) = overlay_action_rects(selection, client);

        assert!(confirm.top > selection.bottom);
        assert_eq!(confirm.top, cancel.top);
        assert!(confirm.left >= 12);
        assert!(cancel.right <= 788);
    }

    #[test]
    fn zone_window_matching_requires_one_unique_window() {
        let windows = vec![
            Some(ScreenRect {
                x: 0,
                y: 0,
                width: 400,
                height: 300,
            }),
            Some(ScreenRect {
                x: 400,
                y: 0,
                width: 400,
                height: 300,
            }),
        ];
        assert_eq!(
            match_zone_window(&windows, 120, 100),
            ZoneWindowMatch::Unique(0)
        );
        assert_eq!(
            match_zone_window(&windows, 420, 100),
            ZoneWindowMatch::Unique(1)
        );
        assert_eq!(match_zone_window(&windows, 900, 100), ZoneWindowMatch::None);

        let overlapping = vec![
            windows[0],
            Some(ScreenRect {
                x: 300,
                y: 0,
                width: 400,
                height: 300,
            }),
        ];
        assert_eq!(
            match_zone_window(&overlapping, 350, 100),
            ZoneWindowMatch::Ambiguous
        );
    }
}
