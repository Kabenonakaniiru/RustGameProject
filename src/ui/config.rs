use eframe::egui;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// アプリケーション全体のタイトル
pub const APP_TITLE: &str = "冒険者ギルド経営シミュレーション";

/// 設定ファイルのデフォルトパス
pub const SETTINGS_FILE_PATH: &str = "user_settings.json";

/// ウィンドウの標準サイズ
pub const DEFAULT_WINDOW_WIDTH: f32 = 1400.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 800.0;

/// ウィンドウの最小サイズ（レスポンシブ化により小型ディスプレイにも対応）
pub const MIN_WINDOW_WIDTH: f32 = 800.0;
pub const MIN_WINDOW_HEIGHT: f32 = 520.0;

/// ウィンドウ解像度プリセット
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum WindowSizePreset {
    /// 自動（現在表示中の画面サイズに最も近いサイズを自動検出・最適化）
    Auto,
    /// 小型ディスプレイ・ノートPC向け (1024 x 640, 16:10)
    Compact,
    /// 標準推奨サイズ (1400 x 800, 7:4)
    Standard,
    /// ワイド高解像度 (1600 x 900, 16:9)
    Large,
    /// フルHD (1920 x 1080, 16:9)
    FullHd,
    /// WQHD / 2.5K (2560 x 1440, 16:9)
    Wqhd,
    /// 4K / Ultra HD (3840 x 2160, 16:9)
    FourK,
    /// 任意のカスタム解像度
    Custom(f32, f32),
}

const fn default_window_preset() -> WindowSizePreset {
    WindowSizePreset::Auto
}

impl WindowSizePreset {
    /// 固定解像度プリセット一覧（昇順）
    pub const FIXED_PRESETS: [Self; 6] = [
        Self::Compact,
        Self::Standard,
        Self::Large,
        Self::FullHd,
        Self::Wqhd,
        Self::FourK,
    ];

    /// UI設定メニューで選択可能なプリセット一覧（Autoを含む）
    pub const ALL: [Self; 7] = [
        Self::Auto,
        Self::Compact,
        Self::Standard,
        Self::Large,
        Self::FullHd,
        Self::Wqhd,
        Self::FourK,
    ];

    /// プリセットの幅と高さを取得
    pub const fn size(&self) -> [f32; 2] {
        match self {
            Self::Auto | Self::FullHd => [1920.0, 1080.0], // Auto は自動検出前の初期推奨サイズ
            Self::Compact => [1024.0, 640.0],
            Self::Standard => [DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT],
            Self::Large => [1600.0, 900.0],
            Self::Wqhd => [2560.0, 1440.0],
            Self::FourK => [3840.0, 2160.0],
            Self::Custom(w, h) => [*w, *h],
        }
    }

    /// 表示用ラベル
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Auto => "自動 (画面サイズに最適化)",
            Self::Compact => "コンパクト (1024x640)",
            Self::Standard => "標準 (1400x800)",
            Self::Large => "ラージ (1600x900)",
            Self::FullHd => "フルHD (1920x1080)",
            Self::Wqhd => "WQHD (2560x1440)",
            Self::FourK => "4K UHD (3840x2160)",
            Self::Custom(_, _) => "カスタム解像度",
        }
    }

    /// アスペクト比 (幅 / 高さ)
    pub fn aspect_ratio(&self) -> f32 {
        let [w, h] = self.size();
        if h > 0.0 { w / h } else { 1.0 }
    }

    /// 与えられた画面解像度（幅、高さ）に最も近い固定プリセットを判定
    pub fn closest_preset(width: f32, height: f32) -> Self {
        let mut best_preset = Self::Standard;
        let mut min_distance = f32::MAX;

        for preset in Self::FIXED_PRESETS {
            let [pw, ph] = preset.size();
            let dw = width - pw;
            let dh = height - ph;
            let distance = dw * dw + dh * dh;

            if distance < min_distance {
                min_distance = distance;
                best_preset = preset;
            }
        }

        best_preset
    }

    /// プリセットに応じた推奨UIズーム倍率
    ///
    /// 高解像度ディスプレイ（4K / WQHD）で文字やUIが小さくなりすぎないよう調整
    pub const fn recommended_zoom(&self) -> f32 {
        match self {
            Self::FourK => 1.8,
            Self::Wqhd => 1.4,
            Self::FullHd => 1.1,
            Self::Large | Self::Standard | Self::Auto | Self::Custom(_, _) => 1.0,
            Self::Compact => 0.9,
        }
    }

    /// 文字列からのパース（環境変数等で使用）
    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "auto" | "detect" => Some(Self::Auto),
            "compact" | "small" => Some(Self::Compact),
            "standard" | "default" => Some(Self::Standard),
            "large" => Some(Self::Large),
            "fullhd" | "1080p" => Some(Self::FullHd),
            "wqhd" | "1440p" | "2k" => Some(Self::Wqhd),
            "fourk" | "4k" | "2160p" | "uhd" => Some(Self::FourK),
            _ => None,
        }
    }
}

/// ユーザー環境設定（ウィンドウサイズ・表示・音量・ゲーム設定など、将来の拡張に対応）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserSettings {
    /// 選択中のウィンドウサイズプリセット
    #[serde(default = "default_window_preset")]
    pub window_preset: WindowSizePreset,
    /// フルスクリーン表示フラグ
    #[serde(default)]
    pub fullscreen: bool,
    /// UIズーム倍率 (0.7 ~ 2.0)
    #[serde(default = "default_zoom_factor")]
    pub zoom_factor: f32,

    // === 将来拡張用設定スロット ===
    /// BGM音量 (0 ~ 100)
    #[serde(default = "default_bgm_volume")]
    pub bgm_volume: u8,
    /// SE（効果音）音量 (0 ~ 100)
    #[serde(default = "default_se_volume")]
    pub se_volume: u8,
    /// ミュートフラグ
    #[serde(default)]
    pub is_muted: bool,
    /// オートセーブ間隔（日数、0で無効）
    #[serde(default = "default_auto_save_interval_days")]
    pub auto_save_interval_days: u32,
}

const fn default_zoom_factor() -> f32 {
    1.0
}

const fn default_bgm_volume() -> u8 {
    80
}

const fn default_se_volume() -> u8 {
    80
}

const fn default_auto_save_interval_days() -> u32 {
    10
}

#[derive(Debug)]
pub enum SettingsLoadError {
    Missing,
    Read(std::io::Error),
    Parse(serde_json::Error),
}

impl std::fmt::Display for SettingsLoadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(formatter, "設定ファイルが存在しません"),
            Self::Read(error) => write!(formatter, "設定ファイルの読込に失敗: {error}"),
            Self::Parse(error) => write!(formatter, "設定ファイルの解析に失敗: {error}"),
        }
    }
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            window_preset: WindowSizePreset::Auto,
            fullscreen: false,
            zoom_factor: 1.0,
            bgm_volume: 80,
            se_volume: 80,
            is_muted: false,
            auto_save_interval_days: 10,
        }
    }
}

impl UserSettings {
    /// 設定内容を egui コンテキストおよび viewport に即時適用
    pub fn apply_to_context(&self, ctx: &egui::Context) {
        ctx.set_zoom_factor(self.zoom_factor);
        let [w, h] = if self.window_preset == WindowSizePreset::Auto {
            ctx.input(|i| i.viewport().monitor_size).map_or_else(
                || self.window_preset.size(),
                |monitor| WindowSizePreset::closest_preset(monitor.x, monitor.y).size(),
            )
        } else {
            self.window_preset.size()
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
    }

    /// 設定をローカルJSONファイルに保存
    pub fn save_to_file(&self, path: &str) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("設定のシリアライズに失敗: {e}"))?;
        save_settings_atomically(path, json.as_bytes())
            .map_err(|e| format!("設定ファイルの安全保存に失敗 ({path}): {e}"))?;
        Ok(())
    }

    pub fn load_from_file(path: &str) -> Result<Self, SettingsLoadError> {
        let content = match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(SettingsLoadError::Missing);
            }
            Err(error) => return Err(SettingsLoadError::Read(error)),
        };
        serde_json::from_str::<Self>(&content).map_err(SettingsLoadError::Parse)
    }

    /// 後方互換用。読み込み失敗時は既定値を返す。
    pub fn load_from_file_or_default(path: &str) -> Self {
        Self::load_from_file(path).unwrap_or_default()
    }
}

fn save_settings_atomically(path: &str, bytes: &[u8]) -> Result<(), std::io::Error> {
    let target = Path::new(path);
    let parent = target
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("user_settings.json");
    let temp_path: PathBuf = loop {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let candidate = parent.join(format!(".{file_name}.tmp-{nonce}"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
                drop(file);
                if let Err(error) = write_result {
                    let _ = std::fs::remove_file(candidate);
                    return Err(error);
                }
                break candidate;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };

    let replace_result = replace_settings_file(&temp_path, target);
    if let Err(error) = replace_result {
        let _ = std::fs::remove_file(&temp_path);
        return Err(error);
    }
    Ok(())
}

fn replace_settings_file(temp_path: &Path, target: &Path) -> Result<(), std::io::Error> {
    replace_settings_file_with(temp_path, target, |from, to| std::fs::rename(from, to))
}

fn replace_settings_file_with(
    temp_path: &Path,
    target: &Path,
    replace: impl FnOnce(&Path, &Path) -> Result<(), std::io::Error>,
) -> Result<(), std::io::Error> {
    if !target.exists() {
        return replace(temp_path, target);
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let backup = target.with_extension(format!(
        "{}.bak-{nonce}",
        target
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("json")
    ));
    std::fs::rename(target, &backup)?;
    if let Err(replace_error) = replace(temp_path, target) {
        if let Err(rollback_error) = std::fs::rename(&backup, target) {
            return Err(std::io::Error::other(format!(
                "{replace_error}; existing settings rollback failed: {rollback_error}"
            )));
        }
        return Err(replace_error);
    }
    let _ = std::fs::remove_file(&backup);
    Ok(())
}

/// ウィンドウおよびGUI起動設定
#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub title: &'static str,
    pub default_size: [f32; 2],
    pub min_size: [f32; 2],
    pub decorations: bool,
    pub resizable: bool,
    pub fullscreen: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: APP_TITLE,
            default_size: WindowSizePreset::Auto.size(),
            min_size: [MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT],
            decorations: true,
            resizable: true,
            fullscreen: false,
        }
    }
}

impl WindowConfig {
    /// 新しいウィンドウ設定を生成
    pub const fn new(title: &'static str, width: f32, height: f32) -> Self {
        Self {
            title,
            default_size: [width, height],
            min_size: [MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT],
            decorations: true,
            resizable: true,
            fullscreen: false,
        }
    }

    /// プリセットからウィンドウ設定を生成
    pub fn from_preset(preset: WindowSizePreset) -> Self {
        Self {
            default_size: preset.size(),
            ..Default::default()
        }
    }

    /// ユーザー環境設定からウィンドウ設定を生成
    pub const fn from_user_settings(settings: &UserSettings) -> Self {
        Self {
            title: APP_TITLE,
            default_size: settings.window_preset.size(),
            min_size: [MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT],
            decorations: true,
            resizable: true,
            fullscreen: settings.fullscreen,
        }
    }

    /// 環境変数からウィンドウ設定を読み込み（未指定時はデフォルト）
    pub fn from_env() -> Self {
        Self::from_settings_and_env(&UserSettings::default())
    }

    /// 保存済みユーザー設定を基本値とし、環境変数指定があれば上書きしてウィンドウ設定を生成
    pub fn from_settings_and_env(settings: &UserSettings) -> Self {
        Self::from_settings_and_vars(settings, |key| std::env::var(key).ok())
    }

    /// 変数取得関数からウィンドウ設定を構築（テストおよび外部設定用）
    pub fn from_vars<F>(get_var: F) -> Self
    where
        F: Fn(&str) -> Option<String>,
    {
        Self::from_settings_and_vars(&UserSettings::default(), get_var)
    }

    /// 設定と変数取得関数から構築（テスト可能）
    pub fn from_settings_and_vars<F>(settings: &UserSettings, get_var: F) -> Self
    where
        F: Fn(&str) -> Option<String>,
    {
        let mut config = Self::from_user_settings(settings);

        // プリセット指定の確認
        if let Some(preset_str) = get_var("GUILD_WINDOW_PRESET")
            && let Some(preset) = WindowSizePreset::from_str_name(&preset_str)
        {
            config.default_size = preset.size();
        }

        // 個別幅・高さ指定の確認（プリセット指定より優先）
        let w_res = get_var("GUILD_WINDOW_WIDTH").and_then(|v| v.parse::<f32>().ok());
        let h_res = get_var("GUILD_WINDOW_HEIGHT").and_then(|v| v.parse::<f32>().ok());
        if let (Some(w), Some(h)) = (w_res, h_res) {
            config.default_size = [w.max(MIN_WINDOW_WIDTH), h.max(MIN_WINDOW_HEIGHT)];
        }

        // フルスクリーン指定
        if let Some(fs) = get_var("GUILD_FULLSCREEN") {
            let fs_lower = fs.to_ascii_lowercase();
            if fs_lower == "1" || fs_lower == "true" {
                config.fullscreen = true;
            } else if fs_lower == "0" || fs_lower == "false" {
                config.fullscreen = false;
            }
        }

        config
    }

    /// サイズ変更可否を設定
    #[must_use]
    pub const fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// フルスクリーン可否を設定
    #[must_use]
    pub const fn with_fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// eframe 起動用の NativeOptions を生成
    pub fn to_native_options(&self) -> eframe::NativeOptions {
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title(self.title)
                .with_decorations(self.decorations)
                .with_resizable(self.resizable)
                .with_fullscreen(self.fullscreen)
                .with_inner_size(self.default_size)
                .with_min_inner_size(self.min_size),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_window_size_presets() {
        let auto = WindowSizePreset::Auto;
        assert_eq!(auto.size(), [1920.0, 1080.0]);

        let compact = WindowSizePreset::Compact;
        assert_eq!(compact.size(), [1024.0, 640.0]);
        assert!((compact.aspect_ratio() - 1.6).abs() < 0.01);

        let standard = WindowSizePreset::Standard;
        assert_eq!(standard.size(), [1400.0, 800.0]);
        assert!((standard.aspect_ratio() - 1.75).abs() < 0.01);

        let large = WindowSizePreset::Large;
        assert_eq!(large.size(), [1600.0, 900.0]);
        assert!((large.aspect_ratio() - (16.0 / 9.0)).abs() < 0.01);

        let fullhd = WindowSizePreset::FullHd;
        assert_eq!(fullhd.size(), [1920.0, 1080.0]);

        let wqhd = WindowSizePreset::Wqhd;
        assert_eq!(wqhd.size(), [2560.0, 1440.0]);
        assert!((wqhd.aspect_ratio() - (16.0 / 9.0)).abs() < 0.01);

        let fourk = WindowSizePreset::FourK;
        assert_eq!(fourk.size(), [3840.0, 2160.0]);
        assert!((fourk.aspect_ratio() - (16.0 / 9.0)).abs() < 0.01);

        assert_eq!(
            WindowSizePreset::from_str_name("auto"),
            Some(WindowSizePreset::Auto)
        );
        assert_eq!(
            WindowSizePreset::from_str_name("compact"),
            Some(WindowSizePreset::Compact)
        );
        assert_eq!(
            WindowSizePreset::from_str_name("standard"),
            Some(WindowSizePreset::Standard)
        );
        assert_eq!(
            WindowSizePreset::from_str_name("large"),
            Some(WindowSizePreset::Large)
        );
        assert_eq!(
            WindowSizePreset::from_str_name("fullhd"),
            Some(WindowSizePreset::FullHd)
        );
        assert_eq!(
            WindowSizePreset::from_str_name("wqhd"),
            Some(WindowSizePreset::Wqhd)
        );
        assert_eq!(
            WindowSizePreset::from_str_name("4k"),
            Some(WindowSizePreset::FourK)
        );
        assert_eq!(WindowSizePreset::from_str_name("unknown"), None);
    }

    #[test]
    fn test_closest_preset_detection() {
        // 4K ディスプレイ -> 4K UHD
        assert_eq!(
            WindowSizePreset::closest_preset(3840.0, 2160.0),
            WindowSizePreset::FourK
        );
        // WQHD ディスプレイ -> WQHD
        assert_eq!(
            WindowSizePreset::closest_preset(2560.0, 1440.0),
            WindowSizePreset::Wqhd
        );
        // フルHD ディスプレイ -> フルHD
        assert_eq!(
            WindowSizePreset::closest_preset(1920.0, 1080.0),
            WindowSizePreset::FullHd
        );
        // WUXGA (1920x1200) -> 最も近いフルHD
        assert_eq!(
            WindowSizePreset::closest_preset(1920.0, 1200.0),
            WindowSizePreset::FullHd
        );
        // 1600x900 -> Large
        assert_eq!(
            WindowSizePreset::closest_preset(1600.0, 900.0),
            WindowSizePreset::Large
        );
        // 1366x768 ノートPC -> Standard
        assert_eq!(
            WindowSizePreset::closest_preset(1366.0, 768.0),
            WindowSizePreset::Standard
        );
        // 1024x768 / 1024x640 -> Compact
        assert_eq!(
            WindowSizePreset::closest_preset(1024.0, 768.0),
            WindowSizePreset::Compact
        );
    }

    #[test]
    fn test_recommended_zoom() {
        assert!((WindowSizePreset::FourK.recommended_zoom() - 1.8).abs() < 0.01);
        assert!((WindowSizePreset::Wqhd.recommended_zoom() - 1.4).abs() < 0.01);
        assert!((WindowSizePreset::FullHd.recommended_zoom() - 1.1).abs() < 0.01);
        assert!((WindowSizePreset::Large.recommended_zoom() - 1.0).abs() < 0.01);
        assert!((WindowSizePreset::Standard.recommended_zoom() - 1.0).abs() < 0.01);
        assert!((WindowSizePreset::Compact.recommended_zoom() - 0.9).abs() < 0.01);
    }

    #[test]
    fn test_window_config_preset_and_options() {
        let config = WindowConfig::from_preset(WindowSizePreset::Large)
            .with_resizable(true)
            .with_fullscreen(false);

        assert_eq!(config.default_size, [1600.0, 900.0]);
        assert!(config.resizable);
        assert!(!config.fullscreen);

        let options = config.to_native_options();
        assert_eq!(options.viewport.title, Some(APP_TITLE.to_string()));
    }

    #[test]
    fn test_window_config_from_vars() {
        // 個別指定テスト
        let mut vars = HashMap::new();
        vars.insert("GUILD_WINDOW_WIDTH", "1200".to_string());
        vars.insert("GUILD_WINDOW_HEIGHT", "700".to_string());
        vars.insert("GUILD_FULLSCREEN", "true".to_string());
        let config = WindowConfig::from_vars(|k| vars.get(k).cloned());
        assert_eq!(config.default_size, [1200.0, 700.0]);
        assert!(config.fullscreen);

        // プリセット指定テスト
        let mut vars2 = HashMap::new();
        vars2.insert("GUILD_WINDOW_PRESET", "compact".to_string());
        let config_preset = WindowConfig::from_vars(|k| vars2.get(k).cloned());
        assert_eq!(config_preset.default_size, [1024.0, 640.0]);
        assert!(!config_preset.fullscreen);
    }

    #[test]
    fn test_user_settings_roundtrip() {
        let mut settings = UserSettings::default();
        settings.window_preset = WindowSizePreset::Large;
        settings.zoom_factor = 1.2;
        settings.bgm_volume = 65;
        settings.fullscreen = true;

        let json = serde_json::to_string(&settings).expect("serialize failed");
        let restored: UserSettings = serde_json::from_str(&json).expect("deserialize failed");

        assert_eq!(restored.window_preset, WindowSizePreset::Large);
        assert!((restored.zoom_factor - 1.2).abs() < 0.001);
        assert_eq!(restored.bgm_volume, 65);
        assert!(restored.fullscreen);
    }

    #[test]
    fn test_user_settings_default_values() {
        let defaults = UserSettings::default();

        assert_eq!(defaults.window_preset, WindowSizePreset::Auto);
        assert!(!defaults.fullscreen);
        assert!((defaults.zoom_factor - 1.0).abs() < 0.001);
        assert_eq!(defaults.bgm_volume, 80);
        assert_eq!(defaults.se_volume, 80);
        assert!(!defaults.is_muted);
        assert_eq!(defaults.auto_save_interval_days, 10);
    }

    #[test]
    fn test_user_settings_file_save_and_load() {
        let test_path = "test_user_settings_tmp.json";

        // テスト用にカスタム設定を作成
        let mut settings = UserSettings::default();
        settings.window_preset = WindowSizePreset::Compact;
        settings.zoom_factor = 1.5;
        settings.auto_save_interval_days = 5;
        settings.se_volume = 40;
        settings.is_muted = true;

        // 保存
        settings
            .save_to_file(test_path)
            .expect("save should succeed");

        // 読み込み
        let loaded = UserSettings::load_from_file_or_default(test_path);
        assert_eq!(loaded.window_preset, WindowSizePreset::Compact);
        assert!((loaded.zoom_factor - 1.5).abs() < 0.001);
        assert_eq!(loaded.auto_save_interval_days, 5);
        assert_eq!(loaded.se_volume, 40);
        assert!(loaded.is_muted);

        // テストファイル削除
        let _ = std::fs::remove_file(test_path);
    }

    #[test]
    fn test_user_settings_load_missing_file_returns_default() {
        let loaded = UserSettings::load_from_file_or_default("nonexistent_settings_file.json");
        let defaults = UserSettings::default();
        assert_eq!(loaded, defaults);
    }

    #[test]
    fn test_user_settings_load_corrupted_file_returns_default() {
        let test_path = "test_corrupted_settings_tmp.json";
        std::fs::write(test_path, "{ not valid json }}}").expect("write failed");

        assert!(matches!(
            UserSettings::load_from_file(test_path),
            Err(SettingsLoadError::Parse(_))
        ));
        let loaded = UserSettings::load_from_file_or_default(test_path);
        let defaults = UserSettings::default();
        assert_eq!(loaded, defaults);

        let _ = std::fs::remove_file(test_path);
    }

    #[test]
    fn test_user_settings_missing_and_legacy_json_are_distinguished() {
        let missing = "test_missing_settings_distinct.json";
        let _ = std::fs::remove_file(missing);
        assert!(matches!(
            UserSettings::load_from_file(missing),
            Err(SettingsLoadError::Missing)
        ));

        let legacy_path = "test_legacy_settings_tmp.json";
        std::fs::write(
            legacy_path,
            r#"{"window_preset":"Standard","fullscreen":true,"zoom_factor":1.2}"#,
        )
        .expect("legacy settings should be writable");
        let loaded =
            UserSettings::load_from_file(legacy_path).expect("legacy settings should load");
        assert_eq!(loaded.window_preset, WindowSizePreset::Standard);
        assert!(loaded.fullscreen);
        assert_eq!(loaded.bgm_volume, 80);
        assert_eq!(loaded.se_volume, 80);
        assert!(!loaded.is_muted);
        assert_eq!(loaded.auto_save_interval_days, 10);
        let _ = std::fs::remove_file(legacy_path);
    }

    #[test]
    fn test_settings_replace_failure_keeps_existing_file() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let temp_dir = std::env::temp_dir();
        let target = temp_dir.join(format!("test_settings_target_{nonce}.json"));
        let temp = temp_dir.join(format!("test_settings_temp_{nonce}.json"));
        std::fs::write(&target, b"existing settings").expect("existing settings should exist");
        std::fs::write(&temp, b"new settings").expect("temporary settings should exist");

        let error = replace_settings_file_with(&temp, &target, |_temp, _target| {
            Err(std::io::Error::other("simulated settings replace failure"))
        })
        .expect_err("replace_settings_file should return the simulated failure");
        assert!(
            error
                .to_string()
                .contains("simulated settings replace failure")
        );
        assert_eq!(
            std::fs::read(&target).expect("existing settings should remain readable"),
            b"existing settings"
        );
        let _ = std::fs::remove_file(temp);
        let _ = std::fs::remove_file(target);
    }

    #[test]
    fn test_window_config_from_user_settings() {
        let mut settings = UserSettings::default();
        settings.window_preset = WindowSizePreset::FullHd;
        settings.fullscreen = true;

        let config = WindowConfig::from_user_settings(&settings);
        assert_eq!(config.default_size, [1920.0, 1080.0]);
        assert!(config.fullscreen);
        assert_eq!(config.title, APP_TITLE);
    }
}
