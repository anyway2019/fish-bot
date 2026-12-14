#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    English,
    #[default]
    Chinese,
}

impl Language {
    pub fn from_code(value: &str) -> Self {
        match value {
            "en" => Self::English,
            _ => Self::Chinese,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Chinese => "zh",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::English => Self::Chinese,
            Self::Chinese => Self::English,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Chinese => "中文",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Text {
    GameWindow,
    FishingZone,
    KeyBindings,
    NoGameWindow,
    AdvancedSettings,
    NotSet,
    SelectZone,
    FishingKey,
    StopKey,
    Running,
    SelectGameWindow,
    SelectFishingZone,
    Ready,
    Start,
    Stop,
    AdvancedSettingsTitle,
    GameProfile,
    TargetGameProcess,
    SelectOneProcess,
    NoProcessWindows,
    Window,
    RuntimeInfo,
    Back,
    SelectZoneInstruction,
    SelectZoneTitle,
    Confirm,
    Cancel,
    ZonesSet,
    ZoneSelectionInvalid,
    Saved,
    Cancelled,
    ZoneSaved,
}

pub fn tr(language: Language, text: Text) -> &'static str {
    match (language, text) {
        (Language::English, Text::GameWindow) => "GAME WINDOW",
        (Language::Chinese, Text::GameWindow) => "游戏窗口",
        (Language::English, Text::FishingZone) => "FISHING ZONE",
        (Language::Chinese, Text::FishingZone) => "钓鱼区域",
        (Language::English, Text::KeyBindings) => "KEY BINDINGS",
        (Language::Chinese, Text::KeyBindings) => "按键设置",
        (Language::English, Text::NoGameWindow) => "No game window selected",
        (Language::Chinese, Text::NoGameWindow) => "尚未选择游戏窗口",
        (Language::English, Text::AdvancedSettings) => "Advanced Settings",
        (Language::Chinese, Text::AdvancedSettings) => "高级设置",
        (Language::English, Text::NotSet) => "Not set",
        (Language::Chinese, Text::NotSet) => "未设置",
        (Language::English, Text::SelectZone) => "Select Zone",
        (Language::Chinese, Text::SelectZone) => "选择区域",
        (Language::English, Text::FishingKey) => "Fishing Key",
        (Language::Chinese, Text::FishingKey) => "钓鱼按键",
        (Language::English, Text::StopKey) => "Stop Key",
        (Language::Chinese, Text::StopKey) => "停止按键",
        (Language::English, Text::Running) => "Running",
        (Language::Chinese, Text::Running) => "运行中",
        (Language::English, Text::SelectGameWindow) => "Select a game window",
        (Language::Chinese, Text::SelectGameWindow) => "请选择游戏窗口",
        (Language::English, Text::SelectFishingZone) => "Select fishing zone",
        (Language::Chinese, Text::SelectFishingZone) => "请选择钓鱼区域",
        (Language::English, Text::Ready) => "Ready",
        (Language::Chinese, Text::Ready) => "已就绪",
        (Language::English, Text::Start) => "START",
        (Language::Chinese, Text::Start) => "开始",
        (Language::English, Text::Stop) => "STOP",
        (Language::Chinese, Text::Stop) => "停止",
        (Language::English, Text::AdvancedSettingsTitle) => "ADVANCED SETTINGS",
        (Language::Chinese, Text::AdvancedSettingsTitle) => "高级设置",
        (Language::English, Text::GameProfile) => "GAME PROFILE",
        (Language::Chinese, Text::GameProfile) => "游戏版本",
        (Language::English, Text::TargetGameProcess) => "TARGET GAME PROCESS",
        (Language::Chinese, Text::TargetGameProcess) => "目标游戏进程",
        (Language::English, Text::SelectOneProcess) => "Select one process...",
        (Language::Chinese, Text::SelectOneProcess) => "请选择一个进程...",
        (Language::English, Text::NoProcessWindows) => "No visible process windows found.",
        (Language::Chinese, Text::NoProcessWindows) => "没有找到可见进程窗口。",
        (Language::English, Text::Window) => "Window:",
        (Language::Chinese, Text::Window) => "窗口：",
        (Language::English, Text::RuntimeInfo) => {
            "Input: Win32 SendInput   Capture: GDI BitBlt   Runtime: Rust"
        }
        (Language::Chinese, Text::RuntimeInfo) => {
            "输入：Win32 SendInput   截图：GDI BitBlt   引擎：Rust"
        }
        (Language::English, Text::Back) => "Back",
        (Language::Chinese, Text::Back) => "返回",
        (Language::English, Text::SelectZoneInstruction) => {
            "Drag over a bobber. The game window is detected automatically. Confirm to save; Esc cancels."
        }
        (Language::Chinese, Text::SelectZoneInstruction) => {
            "拖动框选鱼漂区域，程序会自动识别所属窗口。点击“确认”保存，按 Esc 取消。"
        }
        (Language::English, Text::SelectZoneTitle) => "Select AutoFish Zone",
        (Language::Chinese, Text::SelectZoneTitle) => "选择钓鱼区域",
        (Language::English, Text::Confirm) => "Confirm",
        (Language::Chinese, Text::Confirm) => "确认",
        (Language::English, Text::Cancel) => "Cancel",
        (Language::Chinese, Text::Cancel) => "取消",
        (Language::English, Text::ZonesSet) => "Zones set",
        (Language::Chinese, Text::ZonesSet) => "已设置区域",
        (Language::English, Text::ZoneSelectionInvalid) => {
            "The zone must be inside exactly one selected game window. Drag again."
        }
        (Language::Chinese, Text::ZoneSelectionInvalid) => {
            "框选区域必须位于一个已选游戏窗口内，请重新拖动框选。"
        }
        (Language::English, Text::Saved) => "Saved",
        (Language::Chinese, Text::Saved) => "已保存",
        (Language::English, Text::Cancelled) => "Cancelled",
        (Language::Chinese, Text::Cancelled) => "已取消",
        (Language::English, Text::ZoneSaved) => {
            "Zone saved. Returning to the main screen..."
        }
        (Language::Chinese, Text::ZoneSaved) => "区域已保存，正在返回主界面…",
    }
}

#[cfg(test)]
mod tests {
    use super::{tr, Language, Text};

    #[test]
    fn language_pack_has_both_languages() {
        assert_eq!(tr(Language::English, Text::Start), "START");
        assert_eq!(tr(Language::Chinese, Text::Start), "开始");
        assert_eq!(tr(Language::English, Text::Confirm), "Confirm");
        assert_eq!(tr(Language::Chinese, Text::Cancel), "取消");
        assert_eq!(tr(Language::Chinese, Text::ZonesSet), "已设置区域");
        assert!(tr(Language::English, Text::ZoneSelectionInvalid).contains("exactly one"));
        assert_eq!(tr(Language::Chinese, Text::Saved), "已保存");
        assert_eq!(Language::Chinese.toggle(), Language::English);
    }
}
