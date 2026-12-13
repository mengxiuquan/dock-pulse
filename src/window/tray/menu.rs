// 原生 Win32 简体中文系统托盘与浮窗右键菜单（含 15 款实体器物与极致拟物风格直选，零 Emoji）

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, SetForegroundWindow, TrackPopupMenu,
    HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, MF_UNCHECKED,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD,
};

use crate::config::AppConfig;
use crate::theme::ThemePreset;

/// 托盘与浮窗右键菜单命令枚举
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum TrayCommand {
    ToggleClickThrough = 1001,
    OpenConsoleNet = 1002,
    OpenConsoleDisk = 1003,
    ResetCenterTop = 1004,
    TestWeChatNotify = 1005,
    TogglePrivacyMode = 1006,
    ThemeMecha = 1010,
    ThemeLiquid = 1011,
    ThemeTube = 1012,
    ThemeCrystal = 1013,
    ThemeBraun = 1014,
    ThemeSwiss = 1015,
    ThemeWedgwood = 1016,
    ThemeTravertine = 1017,
    ThemeWalnut = 1018,
    ThemeOptical = 1019,
    ThemeMechaFrost = 1021,
    ThemeLabAcrylic = 1022,
    ThemeAmberDrop = 1023,
    ThemeFlipClock = 1024,
    ThemeCrescentGlass = 1025,
    ToggleAudioWave = 1020,
    ToggleAutoStart = 1030,
    ReloadConfig = 1031,
    ExitApp = 1099,
}

impl TrayCommand {
    pub fn from_id(id: u32) -> Option<Self> {
        match id {
            1001 => Some(Self::ToggleClickThrough),
            1002 => Some(Self::OpenConsoleNet),
            1003 => Some(Self::OpenConsoleDisk),
            1004 => Some(Self::ResetCenterTop),
            1005 => Some(Self::TestWeChatNotify),
            1006 => Some(Self::TogglePrivacyMode),
            1010 => Some(Self::ThemeMecha),
            1011 => Some(Self::ThemeLiquid),
            1012 => Some(Self::ThemeTube),
            1013 => Some(Self::ThemeCrystal),
            1014 => Some(Self::ThemeBraun),
            1015 => Some(Self::ThemeSwiss),
            1016 => Some(Self::ThemeWedgwood),
            1017 => Some(Self::ThemeTravertine),
            1018 => Some(Self::ThemeWalnut),
            1019 => Some(Self::ThemeOptical),
            1021 => Some(Self::ThemeMechaFrost),
            1022 => Some(Self::ThemeLabAcrylic),
            1023 => Some(Self::ThemeAmberDrop),
            1024 => Some(Self::ThemeFlipClock),
            1025 => Some(Self::ThemeCrescentGlass),
            1020 => Some(Self::ToggleAudioWave),
            1030 => Some(Self::ToggleAutoStart),
            1031 => Some(Self::ReloadConfig),
            1099 => Some(Self::ExitApp),
            _ => None,
        }
    }
}

/// 在当前光标处弹出原生右键菜单并返回选中的命令
pub fn show_context_menu(
    hwnd: HWND,
    cfg: &AppConfig,
    source_summary: &str,
    autostart_on: bool,
) -> Option<TrayCommand> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        let theme_sub = CreatePopupMenu().ok()?;

        let src_line = format!("传感器：{source_summary}");
        append_item(menu, 0, &src_line, MF_STRING | MF_GRAYED);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        append_item(menu, TrayCommand::OpenConsoleNet as usize, "展开控制台 · 进程网速排行 (Ctrl+Alt+N)", MF_STRING);
        append_item(menu, TrayCommand::OpenConsoleDisk as usize, "展开控制台 · 磁盘与外接硬盘盒", MF_STRING);
        append_item(menu, TrayCommand::TestWeChatNotify as usize, "测试微信灵动岛通知效果", MF_STRING);
        append_check(menu, TrayCommand::TogglePrivacyMode as usize, "通知隐私防窥模式 (Ctrl+Alt+P)", cfg.notify_privacy_mode);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        append_check(menu, TrayCommand::ToggleClickThrough as usize, "锁定位置与鼠标穿透 (Ctrl+Alt+L)", cfg.click_through);
        append_item(menu, TrayCommand::ResetCenterTop as usize, "重置至屏幕顶边正居中", MF_STRING);
        append_check(menu, TrayCommand::ToggleAudioWave as usize, "桌面音乐封面与动态声波", cfg.enable_audio_wave);

        let presets = [
            (TrayCommand::ThemeMecha, ThemePreset::MechaAmber),
            (TrayCommand::ThemeLiquid, ThemePreset::LiquidSplit),
            (TrayCommand::ThemeTube, ThemePreset::VacuumTube),
            (TrayCommand::ThemeCrystal, ThemePreset::EmeraldCrystal),
            (TrayCommand::ThemeBraun, ThemePreset::BraunCeramic),
            (TrayCommand::ThemeSwiss, ThemePreset::SwissHorology),
            (TrayCommand::ThemeWedgwood, ThemePreset::WedgwoodPorcelain),
            (TrayCommand::ThemeTravertine, ThemePreset::TravertineVilla),
            (TrayCommand::ThemeWalnut, ThemePreset::EuropeanWalnut),
            (TrayCommand::ThemeOptical, ThemePreset::OpticalGlass),
            (TrayCommand::ThemeMechaFrost, ThemePreset::MechaFrost),
            (TrayCommand::ThemeLabAcrylic, ThemePreset::LabAcrylic),
            (TrayCommand::ThemeAmberDrop, ThemePreset::AmberDrop),
            (TrayCommand::ThemeFlipClock, ThemePreset::FlipClock),
            (TrayCommand::ThemeCrescentGlass, ThemePreset::CrescentGlass),
        ];
        for (cmd, preset) in presets {
            append_check(theme_sub, cmd as usize, preset.display_name_zh(), cfg.theme == preset);
        }
        append_sub(menu, theme_sub, "实体器物风格主题（15 款）");

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append_check(menu, TrayCommand::ToggleAutoStart as usize, "开机自启动", autostart_on);
        append_item(menu, TrayCommand::ReloadConfig as usize, "重新加载配置", MF_STRING);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append_item(menu, TrayCommand::ExitApp as usize, "退出 Dock Pulse", MF_STRING);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        TrayCommand::from_id(cmd.0 as u32)
    }
}

unsafe fn append_item(menu: HMENU, id: usize, text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS) {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let _ = AppendMenuW(menu, flags, id, PCWSTR(wide.as_ptr()));
}

unsafe fn append_check(menu: HMENU, id: usize, text: &str, checked: bool) {
    let flag = if checked { MF_STRING | MF_CHECKED } else { MF_STRING | MF_UNCHECKED };
    append_item(menu, id, text, flag);
}

unsafe fn append_sub(parent: HMENU, sub: HMENU, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let _ = AppendMenuW(parent, MF_POPUP, sub.0 as usize, PCWSTR(wide.as_ptr()));
}
