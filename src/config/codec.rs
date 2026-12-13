// 零重依赖轻量 TOML 编解码器与便携配置路径解析器
// 省去 serde/toml 约 400KB 二进制体积，同时保留中文注释与强容错解析。

use std::fs;
use std::path::{Path, PathBuf};

use super::{AppConfig, BackdropMode};
use crate::theme::ThemePreset;

/// 解析配置文件路径：优先可执行文件同目录（绿色便携）；只读目录回退 %APPDATA%\dock-pulse\
pub fn resolve_config_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable = dir.join("config.toml");
            if portable.exists() || is_dir_writable(dir) {
                return portable;
            }
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = PathBuf::from(appdata).join("dock-pulse");
        let _ = fs::create_dir_all(&dir);
        return dir.join("config.toml");
    }
    PathBuf::from("config.toml")
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".dock_pulse_write_probe");
    if fs::write(&probe, b"ok").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// 加载配置（文件不存在时自动生成默认配置并写盘）
pub fn load_or_create() -> (AppConfig, PathBuf) {
    let path = resolve_config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        return (parse_toml(&content), path);
    }
    let cfg = AppConfig::default();
    let _ = save_to_path(&cfg, &path);
    (cfg, path)
}

/// 将配置写盘为结构清晰的 TOML 文本
pub fn save_to_path(cfg: &AppConfig, path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, serialize_toml(cfg))
}

/// 序列化为标准可读 TOML
pub fn serialize_toml(cfg: &AppConfig) -> String {
    format!(
        "# Dock Pulse 配置文件（可手动编辑后在托盘点击「重新加载配置」）\n\
        [window]\n\
        center_x = {}\n\
        top_y = {}\n\
        auto_center_top = {}\n\
        theme = \"{}\"            # mecha_amber | liquid_split | vacuum_tube | emerald_crystal | braun_ceramic | swiss_horology | wedgwood_porcelain | travertine_villa | european_walnut | optical_glass | mecha_frost | lab_acrylic | amber_drop | flip_clock | crescent_glass\n\
        backdrop = \"{}\"         # solid_alpha | acrylic\n\
        click_through = {}\n\
        edge_snap = {}\n\
        enable_audio_wave = {}\n\
        notify_privacy_mode = {}\n\n\
        [monitor]\n\
        interval_ms = {}\n\
        warn_temp_c = {:.1}\n\
        crit_temp_c = {:.1}\n",
        cfg.center_x,
        cfg.top_y,
        cfg.auto_center_top,
        cfg.theme.as_str(),
        cfg.backdrop.as_str(),
        cfg.click_through,
        cfg.edge_snap,
        cfg.enable_audio_wave,
        cfg.notify_privacy_mode,
        cfg.interval_ms,
        cfg.warn_temp_c,
        cfg.crit_temp_c,
    )
}

/// 解析 TOML 文本（容错性强，未知键或坏值保留默认）
pub fn parse_toml(input: &str) -> AppConfig {
    let mut cfg = AppConfig::default();
    for raw_line in input.lines() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "center_x" => if let Ok(n) = val.parse() { cfg.center_x = n; },
            "top_y" => if let Ok(n) = val.parse() { cfg.top_y = n; },
            "auto_center_top" => if let Ok(b) = val.parse() { cfg.auto_center_top = b; },
            "theme" => cfg.theme = ThemePreset::from_str(&unquote(val)),
            "backdrop" => cfg.backdrop = BackdropMode::from_str(&unquote(val)),
            "click_through" => if let Ok(b) = val.parse() { cfg.click_through = b; },
            "edge_snap" => if let Ok(b) = val.parse() { cfg.edge_snap = b; },
            "enable_audio_wave" => if let Ok(b) = val.parse() { cfg.enable_audio_wave = b; },
            "notify_privacy_mode" => if let Ok(b) = val.parse() { cfg.notify_privacy_mode = b; },
            "interval_ms" => if let Ok(n) = val.parse::<u64>() { cfg.interval_ms = n.clamp(500, 10_000); },
            "warn_temp_c" => if let Ok(f) = val.parse::<f32>() { if f.is_finite() { cfg.warn_temp_c = f; } },
            "crit_temp_c" => if let Ok(f) = val.parse::<f32>() { if f.is_finite() { cfg.crit_temp_c = f; } },
            _ => {}
        }
    }
    cfg
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..i],
            _ => {}
        }
    }
    line
}

fn unquote(val: &str) -> String {
    let trimmed = val.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toml_roundtrip() {
        let mut cfg = AppConfig::default();
        cfg.center_x = 1280;
        cfg.top_y = 12;
        cfg.auto_center_top = false;
        cfg.theme = ThemePreset::CrescentGlass;
        cfg.notify_privacy_mode = true;

        let text = serialize_toml(&cfg);
        let parsed = parse_toml(&text);
        assert_eq!(parsed, cfg);
        assert_eq!(ThemePreset::CrescentGlass.next(), ThemePreset::MechaAmber);
    }

    #[test]
    fn test_toml_fault_tolerance() {
        let bad = "center_x = not_a_number\ntheme = \"unknown\"\ninterval_ms = 50\n";
        let parsed = parse_toml(bad);
        assert_eq!(parsed.center_x, -1);
        assert_eq!(parsed.theme, ThemePreset::MechaAmber);
        assert_eq!(parsed.interval_ms, 500);
    }
}
