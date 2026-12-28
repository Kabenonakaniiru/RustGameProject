use crate::core::{self, GameState, MetaState, SaveSlotInfo};
use crate::ui::config::{SETTINGS_FILE_PATH, UserSettings, WindowSizePreset};
use crate::ui::views::setup::{SetupAction, SetupForm};
use crate::ui::views::title_screen::{SlotSelectAction, TitleAction};
use crate::ui::{Tab, views};
use eframe::egui;

/// アプリケーションの画面フェーズ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppPhase {
    TitleScreen,    // タイトル画面
    SlotSelectNew,  // 新規開業用スロット選択
    InitialSetup,   // ギルド初期設定画面
    SlotSelectLoad, // ロード用スロット選択
    InGame,         // ゲーム本編
}

#[derive(Debug)]
pub struct GuildApp {
    pub phase: AppPhase,
    pub setup_form: SetupForm,
    pub state: GameState,
    pub current_tab: Tab,
    pub status_message: Option<String>,
    pub settings: UserSettings,
    pub is_settings_open: bool,
    /// 初回モニターサイズ自動検出の完了フラグ
    pub has_auto_adjusted_size: bool,
    /// 現在プレイ中のセーブスロット番号（0 = 未割り当て）
    pub current_slot: usize,
    /// スロット選択画面用キャッシュ
    pub save_slots: Vec<SaveSlotInfo>,
    /// 上書き確認待ちのスロット番号
    pub pending_overwrite_slot: Option<usize>,
    pub meta: MetaState,
    pub meta_synced_for_current_result: bool,
}

impl Default for GuildApp {
    fn default() -> Self {
        Self::new()
    }
}

impl GuildApp {
    #[must_use]
    pub fn new() -> Self {
        let (settings, settings_load_error) = match UserSettings::load_from_file(SETTINGS_FILE_PATH)
        {
            Ok(settings) => (settings, None),
            Err(crate::ui::config::SettingsLoadError::Missing) => (UserSettings::default(), None),
            Err(error) => (
                UserSettings::default(),
                Some(format!("❌ 設定読込失敗（既定値で起動）: {error}")),
            ),
        };
        let (meta, meta_load_error) = match core::load_meta(core::META_FILE_PATH) {
            Ok(meta) => (meta, None),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (MetaState::new(), None),
            Err(error) => (
                MetaState::new(),
                Some(format!("周回データ読込失敗（新規データで開始）: {error}")),
            ),
        };
        Self {
            phase: AppPhase::TitleScreen,
            setup_form: SetupForm::default(),
            state: GameState::new_default(),
            current_tab: Tab::GuildOverview,
            status_message: match (settings_load_error, meta_load_error) {
                (Some(settings_error), Some(meta_error)) => {
                    Some(format!("{settings_error}\n{meta_error}"))
                }
                (Some(error), None) | (None, Some(error)) => Some(error),
                (None, None) => None,
            },
            settings,
            is_settings_open: false,
            has_auto_adjusted_size: false,
            current_slot: 0,
            save_slots: Vec::new(),
            pending_overwrite_slot: None,
            meta,
            meta_synced_for_current_result: false,
        }
    }

    /// セーブスロット一覧をリフレッシュして返す
    pub fn refresh_save_slots(&mut self) -> &Vec<SaveSlotInfo> {
        self.save_slots = core::list_save_slots();
        &self.save_slots
    }

    /// セーブデータが1件以上存在するか確認
    #[must_use]
    pub fn has_any_save_data() -> bool {
        !core::list_save_slots().is_empty()
    }

    /// 初期設定フォームの内容で新規ゲームを開始（指定スロットに保存）
    pub fn start_new_game(&mut self, slot: usize) {
        let seed = self.setup_form.seed();
        self.state = GameState::new_with_profile(
            &self.setup_form.guild_name,
            &self.setup_form.master_name,
            &self.setup_form.location,
            seed,
        );
        for blueprint in &self.meta.unlocked_blueprints {
            match blueprint.as_str() {
                "本拠点拡張図面" => {
                    self.state.facility_levels.headquarters =
                        (self.state.facility_levels.headquarters + 1).min(5);
                }
                "訓練所拡張図面" => {
                    self.state.facility_levels.training_dojo =
                        (self.state.facility_levels.training_dojo + 1).min(5);
                }
                "倉庫拡張図面" => {
                    self.state.facility_levels.warehouse =
                        (self.state.facility_levels.warehouse + 1).min(5);
                }
                "殿堂拡張図面" => {
                    self.state.facility_levels.warehouse =
                        (self.state.facility_levels.warehouse + 1).min(5);
                    self.state.training_dojo.max_trainees = self.state.trainee_limit();
                }
                _ => {}
            }
        }
        self.current_slot = slot;
        self.current_tab = Tab::GuildOverview;
        self.meta_synced_for_current_result = false;
        self.status_message = Some(format!(
            "🏰 ギルド『{}』が開業しました！",
            self.state.guild_name
        ));
        // 新規開業時に即セーブ
        self.save();
        self.phase = AppPhase::InGame;
    }

    /// 現在のスロットに保存（スロット未割り当ての場合はスロット1を使用）
    pub fn save(&mut self) {
        self.save_to_current_slot_in_dir(std::path::Path::new(core::SAVE_DIR), false);
    }

    /// 日付を1日進め、条件を満たせば現在スロットへオートセーブを実行する
    pub fn advance_day(&mut self) {
        self.advance_day_in_dir(std::path::Path::new(core::SAVE_DIR));
    }

    /// オートセーブを実行すべき条件を満たしているか判定する
    #[must_use]
    pub const fn should_auto_save(&self) -> bool {
        should_auto_save_on_day(
            self.state.day,
            self.settings.auto_save_interval_days,
            self.state.game_over,
            self.state.game_cleared,
        )
    }

    pub(crate) fn advance_day_in_dir(&mut self, save_dir: &std::path::Path) {
        let prev_day = self.state.day;
        self.state.advance_day();
        self.status_message = None;

        if self.state.day > prev_day && self.should_auto_save() {
            self.save_to_current_slot_in_dir(save_dir, true);
        }
    }

    fn save_to_current_slot_in_dir(&mut self, save_dir: &std::path::Path, is_auto: bool) {
        let slot = if self.current_slot == 0 {
            1
        } else {
            self.current_slot
        };
        match core::save_game_to_slot_in_dir(&self.state, slot, save_dir) {
            Ok(()) => {
                self.current_slot = slot;
                if is_auto {
                    // 日誌は膨張させず、ヘッダーに簡潔な通知のみを表示する
                    self.status_message = Some(format!("💾 オートセーブ完了 (スロット{slot})"));
                } else {
                    let msg = format!("💾 スロット{slot}に保存しました");
                    self.state.add_log(&msg);
                    self.status_message = Some(msg);
                }
            }
            Err(e) => {
                let prefix = if is_auto {
                    "オートセーブ失敗"
                } else {
                    "セーブ失敗"
                };
                self.status_message = Some(format!("❌ {prefix}: {e}"));
            }
        }
    }

    /// 指定スロットからロード
    pub fn load_slot(&mut self, slot: usize) {
        match core::load_game_from_slot(slot) {
            Ok(loaded_state) => {
                self.state = loaded_state;
                self.current_slot = slot;
                self.meta_synced_for_current_result = false;
                self.phase = AppPhase::InGame;
                let msg = format!("📂 スロット{slot}から読み込みました");
                self.state.add_log(&msg);
                self.status_message = Some(msg);
            }
            Err(e) => {
                let msg = format!("❌ ロード失敗: {e}");
                self.status_message = Some(msg);
            }
        }
    }

    fn sync_meta_from_state(&mut self) {
        self.meta
            .record_highest_rank(format!("{:?}", self.state.guild_rank).as_str());
        for entry in &self.state.hall_of_fame {
            self.meta.record_adventurer(entry.clone());
        }
        if self.meta.hall_of_fame.len() >= 10 {
            self.meta.unlock_blueprint("殿堂拡張図面");
        }
        self.meta.record_playthrough_end(self.state.rng_seed);
        if self.state.game_cleared {
            self.meta.unlock_blueprint("本拠点拡張図面");
        }
        if self.state.game_over {
            self.meta.unlock_blueprint("訓練所拡張図面");
        }
        if let Err(error) = core::save_meta(&self.meta, core::META_FILE_PATH) {
            self.status_message = Some(format!("周回データ保存失敗: {error}"));
        }
    }
}

impl eframe::App for GuildApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // 初回起動時または Auto 設定時の画面サイズ自動検出・最適化
        if !self.has_auto_adjusted_size
            && let Some(monitor_size) = ui.ctx().input(|i| i.viewport().monitor_size)
        {
            if self.settings.window_preset == WindowSizePreset::Auto {
                let closest = WindowSizePreset::closest_preset(monitor_size.x, monitor_size.y);
                let [w, h] = closest.size();
                let zoom = closest.recommended_zoom();

                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                self.settings.window_preset = closest;
                self.settings.zoom_factor = zoom;
            }
            self.has_auto_adjusted_size = true;
        }

        // キーボードショートカット
        ui.input(|i| {
            // Esc キーで設定メニューの開閉をトグル
            if i.key_pressed(egui::Key::Escape) {
                self.is_settings_open = !self.is_settings_open;
            }

            // ズーム操作ショートカット (Ctrl + '+' / '-' / '0')
            if i.modifiers.command || i.modifiers.ctrl {
                if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                    self.settings.zoom_factor = (self.settings.zoom_factor + 0.1).min(2.0);
                } else if i.key_pressed(egui::Key::Minus) {
                    self.settings.zoom_factor = (self.settings.zoom_factor - 0.1).max(0.7);
                } else if i.key_pressed(egui::Key::Num0) {
                    self.settings.zoom_factor = 1.0;
                }
            }
        });

        // UI全体のズーム倍率を反映
        ui.ctx().set_zoom_factor(self.settings.zoom_factor);

        match self.phase {
            AppPhase::TitleScreen => {
                egui::CentralPanel::default().show(ui, |ui| {
                    let has_saves = Self::has_any_save_data();
                    let action = views::title_screen::render_title(ui, has_saves, &self.meta);
                    match action {
                        TitleAction::NewGame => {
                            self.refresh_save_slots();
                            self.phase = AppPhase::SlotSelectNew;
                        }
                        TitleAction::LoadGame => {
                            self.refresh_save_slots();
                            self.phase = AppPhase::SlotSelectLoad;
                        }
                        TitleAction::OpenSettings => {
                            self.is_settings_open = true;
                        }
                        TitleAction::None => {}
                    }
                });
            }
            AppPhase::SlotSelectNew => {
                egui::CentralPanel::default().show(ui, |ui| {
                    let action = views::title_screen::render_slot_select_new(ui, &self.save_slots);
                    match action {
                        SlotSelectAction::SelectSlot(slot) => {
                            if let Some(info) = self
                                .save_slots
                                .iter()
                                .find(|save_slot| save_slot.slot == slot)
                            {
                                self.pending_overwrite_slot = Some(slot);
                                let _ = info;
                            } else {
                                self.phase = AppPhase::InitialSetup;
                                self.current_slot = slot;
                            }
                        }
                        SlotSelectAction::Back => {
                            self.phase = AppPhase::TitleScreen;
                        }
                        SlotSelectAction::DeleteCorrupted(slot) => {
                            if let Err(error) = core::delete_save_slot(slot) {
                                self.status_message =
                                    Some(format!("破損スロット削除失敗: {error}"));
                            }
                            self.refresh_save_slots();
                        }
                        SlotSelectAction::None => {}
                    }
                });

                if let Some(slot) = self.pending_overwrite_slot {
                    let is_corrupted = self
                        .save_slots
                        .iter()
                        .find(|save_slot| save_slot.slot == slot)
                        .is_some_and(|save_slot| {
                            save_slot.status == core::SaveSlotStatus::Corrupted
                        });
                    let mut confirmed = false;
                    let mut cancelled = false;
                    egui::Window::new("セーブスロットの上書き確認")
                        .collapsible(false)
                        .resizable(false)
                        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                        .show(ui.ctx(), |ui| {
                            if is_corrupted {
                                ui.label(format!(
                                    "スロット{slot}には破損・読込不能のデータがあります。"
                                ));
                                ui.label("上書きすると元のデータは復元できません。");
                            } else {
                                ui.label(format!("スロット{slot}の既存セーブを上書きしますか？"));
                                ui.label(
                                    "上書きすると現在保存されているギルドデータは失われます。",
                                );
                            }
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if ui.button("上書きして開業").clicked() {
                                    confirmed = true;
                                }
                                if ui.button("キャンセル").clicked() {
                                    cancelled = true;
                                }
                            });
                        });
                    if confirmed {
                        self.pending_overwrite_slot = None;
                        self.current_slot = slot;
                        self.phase = AppPhase::InitialSetup;
                    } else if cancelled {
                        self.pending_overwrite_slot = None;
                    }
                }
            }
            AppPhase::InitialSetup => {
                egui::CentralPanel::default().show(ui, |ui| {
                    let action = views::setup::render(ui, &mut self.setup_form);
                    match action {
                        SetupAction::Start => {
                            let slot = if self.current_slot == 0 {
                                1
                            } else {
                                self.current_slot
                            };
                            self.start_new_game(slot);
                        }
                        SetupAction::Back => {
                            self.phase = AppPhase::TitleScreen;
                        }
                        SetupAction::None => {}
                    }
                });
            }
            AppPhase::SlotSelectLoad => {
                egui::CentralPanel::default().show(ui, |ui| {
                    let action = views::title_screen::render_slot_select_load(ui, &self.save_slots);
                    match action {
                        SlotSelectAction::SelectSlot(slot) => {
                            self.load_slot(slot);
                        }
                        SlotSelectAction::Back => {
                            self.phase = AppPhase::TitleScreen;
                        }
                        SlotSelectAction::DeleteCorrupted(slot) => {
                            if let Err(error) = core::delete_save_slot(slot) {
                                self.status_message =
                                    Some(format!("破損スロット削除失敗: {error}"));
                            }
                            self.refresh_save_slots();
                        }
                        SlotSelectAction::None => {}
                    }
                });
            }
            AppPhase::InGame => {
                // 1. トップパネル（ヘッダーバー: 状況サマリー＆ズーム操作）
                egui::Panel::top("header_panel")
                    .frame(egui::Frame::new())
                    .show(ui, |ui| {
                        let action = crate::ui::components::header::render(
                            ui,
                            &self.state,
                            self.status_message.as_deref(),
                            self.settings.zoom_factor,
                        );
                        match action {
                            crate::ui::components::header::HeaderAction::AdvanceDay => {
                                self.advance_day();
                            }
                            crate::ui::components::header::HeaderAction::Save => {
                                self.save();
                            }
                            crate::ui::components::header::HeaderAction::Load => {
                                self.refresh_save_slots();
                                self.phase = AppPhase::SlotSelectLoad;
                            }
                            crate::ui::components::header::HeaderAction::ReturnToTitle => {
                                self.phase = AppPhase::TitleScreen;
                            }
                            crate::ui::components::header::HeaderAction::OpenSettings => {
                                self.is_settings_open = true;
                            }
                            crate::ui::components::header::HeaderAction::ZoomIn => {
                                self.settings.zoom_factor =
                                    (self.settings.zoom_factor + 0.1).min(2.0);
                            }
                            crate::ui::components::header::HeaderAction::ZoomOut => {
                                self.settings.zoom_factor =
                                    (self.settings.zoom_factor - 0.1).max(0.7);
                            }
                            crate::ui::components::header::HeaderAction::ResetZoom => {
                                self.settings.zoom_factor = 1.0;
                            }
                            crate::ui::components::header::HeaderAction::None => {}
                        }
                    });

                // 2. ボトムパネル（フッター: 直近イベントログ＆解像度表示、リサイズ可）
                egui::Panel::bottom("footer_panel")
                    .resizable(true)
                    .default_size(100.0)
                    .min_size(55.0)
                    .max_size(250.0)
                    .frame(egui::Frame::new())
                    .show(ui, |ui| {
                        crate::ui::components::footer::render(ui, &self.state);
                    });

                // 3. レフトサイドパネル（業務ナビゲーション、リサイズ可）
                egui::Panel::left("navigation_panel")
                    .resizable(true)
                    .default_size(200.0)
                    .min_size(150.0)
                    .max_size(300.0)
                    .show(ui, |ui| {
                        ui.add_space(8.0);
                        ui.label("【 ギルド業務メニュー 】");
                        ui.add_space(4.0);

                        for &tab in &Tab::ALL {
                            if ui
                                .selectable_label(
                                    self.current_tab == tab,
                                    tab.label_with_badge(self.state.unconfirmed_new_quests),
                                )
                                .clicked()
                            {
                                if tab == Tab::QuestsAndDispatch {
                                    self.state.acknowledge_new_quests();
                                }
                                self.current_tab = tab;
                            }
                        }

                        ui.add_space(16.0);
                        ui.separator();
                        ui.add_space(8.0);
                        ui.label("【経営アドバイス】");
                        ui.small("冒険者を派遣して素材を買い取り、市場へ売却して利益を上げましょう。固定費の滞納に注意！");

                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);

                        // いつでも開ける環境設定ボタン
                        if ui
                            .button("⚙️ 環境設定メニュー (Esc)")
                            .on_hover_text("ウィンドウサイズや各種設定を変更します")
                            .clicked()
                        {
                            self.is_settings_open = true;
                        }

                        ui.add_space(4.0);
                        if ui
                            .button("🏠 タイトル画面に戻る")
                            .on_hover_text("タイトル画面に戻ります（未保存の進行状況にご注意ください）")
                            .clicked()
                        {
                            self.phase = AppPhase::TitleScreen;
                        }

                        ui.add_space(4.0);
                        ui.small("💡 画面調整: パネル境界をドラッグしてサイズ変更可能です。");
                    });

                // 4. セントラルパネル（選択中タブの詳細画面、縦横スクロール追従）
                egui::CentralPanel::default().show(ui, |ui| {
                    if self.state.game_over || self.state.game_cleared {
                        if !self.meta_synced_for_current_result {
                            self.sync_meta_from_state();
                            self.meta_synced_for_current_result = true;
                        }
                        if views::overview::render_result(ui, &self.state) {
                            self.phase = AppPhase::TitleScreen;
                        }
                        return;
                    }
                    egui::ScrollArea::both().show(ui, |ui| match self.current_tab {
                        Tab::GuildOverview => {
                            views::overview::render(ui, &mut self.state);
                        }
                        Tab::QuestsAndDispatch => {
                            views::quests::render(ui, &mut self.state);
                        }
                        Tab::Adventurers => {
                            views::adventurers::render(ui, &mut self.state);
                        }
                        Tab::MarketAndTrading => {
                            views::market::render(ui, &mut self.state);
                        }
                        Tab::StaffAndFacility => {
                            views::staff::render(ui, &mut self.state);
                        }
                        Tab::FinancialReport => {
                            views::finance::render(ui, &self.state);
                        }
                        Tab::TrainingDojo => {
                            views::training::render(ui, &mut self.state);
                        }
                    });
                });
            }
        }

        // 5. 設定メニュー（モーダルウィンドウ: どの画面からでも最前面に展開可能）
        let settings_action = crate::ui::components::settings::render(
            ui.ctx(),
            self.is_settings_open,
            &mut self.settings,
            &mut self.status_message,
        );
        match settings_action {
            crate::ui::components::settings::SettingsAction::Close => {
                self.is_settings_open = false;
            }
            crate::ui::components::settings::SettingsAction::None => {}
        }
    }
}

/// 指定日・間隔・ゲーム進行状態からオートセーブ要否を判定する
#[must_use]
pub const fn should_auto_save_on_day(
    day: u32,
    interval_days: u32,
    game_over: bool,
    game_cleared: bool,
) -> bool {
    if game_over || game_cleared || interval_days == 0 {
        return false;
    }
    day > 0 && day.is_multiple_of(interval_days)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_temp_save_dir(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rust_game_project_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("Failed to create temp save dir");
        dir
    }

    #[test]
    fn test_should_auto_save_on_day_intervals() {
        // 間隔 0 は無効
        assert!(!should_auto_save_on_day(10, 0, false, false));
        assert!(!should_auto_save_on_day(30, 0, false, false));

        // 0 日目は対象外
        assert!(!should_auto_save_on_day(0, 10, false, false));

        // 間隔 10 日ごとの周期判定
        for day in 1..=9 {
            assert!(!should_auto_save_on_day(day, 10, false, false));
        }
        assert!(should_auto_save_on_day(10, 10, false, false));
        assert!(!should_auto_save_on_day(11, 10, false, false));
        assert!(should_auto_save_on_day(20, 10, false, false));

        // 間隔 1 日ごとなら毎日対象
        assert!(should_auto_save_on_day(2, 1, false, false));

        // ゲームオーバー・クリア時は間隔に一致しても実行しない
        assert!(!should_auto_save_on_day(10, 10, true, false));
        assert!(!should_auto_save_on_day(10, 10, false, true));
    }

    #[test]
    fn test_advance_day_triggers_auto_save_on_interval_without_cluttering_logs() {
        let save_dir = create_temp_save_dir("autosave_interval");
        let mut app = GuildApp::new();
        app.settings = UserSettings {
            auto_save_interval_days: 5,
            ..UserSettings::default()
        };
        app.state = GameState::new_default();
        app.current_slot = 2;

        // 2〜4日目はオートセーブされない
        for expected_day in 2..=4 {
            app.advance_day_in_dir(&save_dir);
            assert_eq!(app.state.day, expected_day);
            assert!(app.status_message.is_none());
            assert!(!core::slot_file_path_in_dir(&save_dir, 2).exists());
        }

        // 5日目にスロット2へオートセーブされる
        app.advance_day_in_dir(&save_dir);
        assert_eq!(app.state.day, 5);
        assert_eq!(
            app.status_message.as_deref(),
            Some("💾 オートセーブ完了 (スロット2)")
        );
        let slot_path = core::slot_file_path_in_dir(&save_dir, 2);
        assert!(slot_path.exists());
        let loaded = core::load_game(&slot_path).expect("Autosave should be readable");
        assert_eq!(loaded.day, 5);

        // 日誌には保存通知を追加して膨張させない
        assert!(
            !app.state
                .logs
                .iter()
                .any(|log| log.contains("オートセーブ") || log.contains("保存しました"))
        );

        // 6日目に進むとステータスメッセージはクリアされる
        app.advance_day_in_dir(&save_dir);
        assert_eq!(app.state.day, 6);
        assert!(app.status_message.is_none());

        let _ = std::fs::remove_dir_all(&save_dir);
    }

    #[test]
    fn test_advance_day_skips_auto_save_when_disabled_or_game_ended() {
        let save_dir = create_temp_save_dir("autosave_disabled");

        // 間隔 0 指定時は何日進めても自動保存されない
        let mut app = GuildApp::new();
        app.settings = UserSettings {
            auto_save_interval_days: 0,
            ..UserSettings::default()
        };
        app.state = GameState::new_default();
        app.current_slot = 1;

        for _ in 0..10 {
            app.advance_day_in_dir(&save_dir);
        }
        assert_eq!(app.state.day, 11);
        assert!(app.status_message.is_none());
        assert!(!core::slot_file_path_in_dir(&save_dir, 1).exists());

        // ゲームオーバー時は自動保存されない
        app.settings.auto_save_interval_days = 5;
        app.state.day = 9;
        app.state.game_over = true;
        app.advance_day_in_dir(&save_dir);
        assert_eq!(app.state.day, 9);
        assert!(!core::slot_file_path_in_dir(&save_dir, 1).exists());

        // ゲームクリア時も自動保存されない
        app.state.game_over = false;
        app.state.game_cleared = true;
        app.advance_day_in_dir(&save_dir);
        assert_eq!(app.state.day, 9);
        assert!(!core::slot_file_path_in_dir(&save_dir, 1).exists());

        let _ = std::fs::remove_dir_all(&save_dir);
    }
}
