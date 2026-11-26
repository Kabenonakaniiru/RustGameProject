use crate::core::{self, GameState, SaveSlotInfo};
use crate::ui::config::{UserSettings, WindowSizePreset, SETTINGS_FILE_PATH};
use crate::ui::views::setup::{SetupAction, SetupForm};
use crate::ui::views::title_screen::{SlotSelectAction, TitleAction};
use crate::ui::{views, Tab};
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
}

impl Default for GuildApp {
    fn default() -> Self {
        Self::new()
    }
}

impl GuildApp {
    #[must_use]
    pub fn new() -> Self {
        let settings = UserSettings::load_from_file_or_default(SETTINGS_FILE_PATH);
        Self {
            phase: AppPhase::TitleScreen,
            setup_form: SetupForm::default(),
            state: GameState::new_default(),
            current_tab: Tab::GuildOverview,
            status_message: None,
            settings,
            is_settings_open: false,
            has_auto_adjusted_size: false,
            current_slot: 0,
            save_slots: Vec::new(),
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
        self.current_slot = slot;
        self.current_tab = Tab::GuildOverview;
        self.status_message = Some(format!("🏰 ギルド『{}』が開業しました！", self.state.guild_name));
        // 新規開業時に即セーブ
        self.save();
        self.phase = AppPhase::InGame;
    }

    /// 現在のスロットに保存（スロット未割り当ての場合はスロット1を使用）
    pub fn save(&mut self) {
        let slot = if self.current_slot == 0 { 1 } else { self.current_slot };
        match core::save_game_to_slot(&self.state, slot) {
            Ok(()) => {
                let msg = format!("💾 スロット{slot}に保存しました");
                self.state.add_log(&msg);
                self.status_message = Some(msg);
                self.current_slot = slot;
            }
            Err(e) => {
                let msg = format!("❌ セーブ失敗: {e}");
                self.status_message = Some(msg);
            }
        }
    }

    /// 指定スロットからロード
    pub fn load_slot(&mut self, slot: usize) {
        match core::load_game_from_slot(slot) {
            Ok(loaded_state) => {
                self.state = loaded_state;
                self.current_slot = slot;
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

                ui.ctx().send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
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
                    let action = views::title_screen::render_title(ui, has_saves);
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
                            self.phase = AppPhase::InitialSetup;
                            // 選択スロットを一時保存（start_new_game に渡す）
                            self.current_slot = slot;
                        }
                        SlotSelectAction::Back => {
                            self.phase = AppPhase::TitleScreen;
                        }
                        SlotSelectAction::None => {}
                    }
                });
            }
            AppPhase::InitialSetup => {
                egui::CentralPanel::default().show(ui, |ui| {
                    let action = views::setup::render(ui, &mut self.setup_form);
                    match action {
                        SetupAction::Start => {
                            let slot = if self.current_slot == 0 { 1 } else { self.current_slot };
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
                                self.state.advance_day();
                                self.status_message = None;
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
                                self.settings.zoom_factor = (self.settings.zoom_factor + 0.1).min(2.0);
                            }
                            crate::ui::components::header::HeaderAction::ZoomOut => {
                                self.settings.zoom_factor = (self.settings.zoom_factor - 0.1).max(0.7);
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
                                .selectable_label(self.current_tab == tab, tab.label())
                                .clicked()
                            {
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
