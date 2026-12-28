use crate::core::{MetaState, SAVE_SLOT_COUNT, SaveSlotInfo, SaveSlotStatus};
use eframe::egui;

/// タイトル画面から返されるアクション
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleAction {
    None,
    NewGame,
    LoadGame,
    OpenSettings,
}

/// スロット選択画面から返されるアクション
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotSelectAction {
    None,
    SelectSlot(usize), // スロット番号 (1〜5)
    Back,
    DeleteCorrupted(usize),
}

/// タイトル画面を描画し、選択されたアクションを返す
pub fn render_title(ui: &mut egui::Ui, has_save_data: bool, meta: &MetaState) -> TitleAction {
    let mut action = TitleAction::None;

    ui.vertical_centered(|ui| {
        ui.add_space(80.0);

        // ゲームタイトル
        ui.label(
            egui::RichText::new("🏰 冒険者ギルド経営シミュレーション")
                .size(34.0)
                .strong()
                .color(egui::Color32::from_rgb(255, 215, 0)),
        );

        ui.add_space(10.0);
        ui.label(
            egui::RichText::new("— 栄光のギルドマスターへの道 —")
                .size(16.0)
                .color(egui::Color32::from_rgb(180, 180, 200)),
        );

        ui.add_space(60.0);

        ui.group(|ui| {
            ui.vertical_centered(|ui| {
                ui.strong("はじめての方へ");
                ui.label(
                    "初めてなら「新規開業」から、ギルド名・マスター名・拠点を設定してください。",
                );
            });
        });

        ui.add_space(16.0);

        // メニューボタン群
        let button_width = 280.0;
        let button_height = 46.0;

        // 新規開業ボタン
        let new_game_btn =
            egui::Button::new(egui::RichText::new("🆕 新規開業").size(18.0).strong())
                .min_size(egui::vec2(button_width, button_height));
        if ui.add(new_game_btn).clicked() {
            action = TitleAction::NewGame;
        }

        ui.add_space(12.0);

        // 続きからボタン（セーブデータがある場合のみ有効）
        let load_btn = egui::Button::new(egui::RichText::new("📂 続きから（ロード）").size(18.0))
            .min_size(egui::vec2(button_width, button_height));
        let load_response = ui.add_enabled(has_save_data, load_btn);
        if load_response.clicked() {
            action = TitleAction::LoadGame;
        }
        if !has_save_data {
            load_response.on_disabled_hover_text("セーブデータが見つかりません");
        }

        ui.add_space(12.0);

        // 環境設定ボタン
        let settings_btn = egui::Button::new(egui::RichText::new("⚙️ 環境設定").size(18.0))
            .min_size(egui::vec2(button_width, button_height));
        if ui.add(settings_btn).clicked() {
            action = TitleAction::OpenSettings;
        }

        ui.add_space(40.0);

        ui.label(format!(
            "周回戦績: {}周目・最高ランク {}・殿堂 {}名",
            meta.playthrough_count,
            meta.highest_guild_rank,
            meta.hall_of_fame.len()
        ));
        if !meta.unlocked_blueprints.is_empty() {
            ui.label(format!(
                "アンロック図面: {}",
                meta.unlocked_blueprints.join("・")
            ));
            ui.collapsing("周回特典の内容", |ui| {
                for blueprint in &meta.unlocked_blueprints {
                    let description = match blueprint.as_str() {
                        "本拠点拡張図面" => "次回以降、本拠点レベルが+1",
                        "訓練所拡張図面" => "次回以降、訓練所レベルが+1",
                        "倉庫拡張図面" => "次回以降、倉庫レベルが+1",
                        "殿堂拡張図面" => "殿堂記録10件達成で倉庫レベルが+1",
                        _ => "未登録の周回特典（次回周回では効果を確認できません）",
                    };
                    ui.label(format!("・{blueprint}: {description}"));
                }
            });
        }
        if !meta.hall_of_fame.is_empty() {
            ui.collapsing("歴代殿堂", |ui| {
                for entry in &meta.hall_of_fame {
                    ui.label(format!(
                        "・{}（{}・{}歳・{}）",
                        entry.name, entry.final_rank, entry.age, entry.reason
                    ));
                }
            });
        }

        // フッターコピーライト等
        ui.label(
            egui::RichText::new("© Adventurer's Guild Management Sim")
                .size(11.0)
                .color(egui::Color32::from_rgb(110, 110, 130)),
        );
    });

    action
}

/// 旧互換シグネチャ（内部的に render_title を呼ぶ）
pub fn render(ui: &mut egui::Ui, has_save_data: bool, meta: &MetaState) -> TitleAction {
    render_title(ui, has_save_data, meta)
}

// ─── スロット選択 UI ─────────────────────────────────────────────

/// スロットのギルドランク表示用ラベル
fn rank_display_label(rank_str: &str) -> &'static str {
    match rank_str {
        "F" => "Fランク",
        "E" => "Eランク",
        "D" => "Dランク",
        "C" => "Cランク",
        "B" => "Bランク",
        "A" => "Aランク",
        "S" => "Sランク（クリア！）",
        _ => "ランク未設定",
    }
}

/// 新規開業用スロット選択画面
pub fn render_slot_select_new(ui: &mut egui::Ui, slots: &[SaveSlotInfo]) -> SlotSelectAction {
    render_slot_select_inner(ui, slots, true)
}

/// ロード用スロット選択画面
pub fn render_slot_select_load(ui: &mut egui::Ui, slots: &[SaveSlotInfo]) -> SlotSelectAction {
    render_slot_select_inner(ui, slots, false)
}

fn render_slot_select_inner(
    ui: &mut egui::Ui,
    slots: &[SaveSlotInfo],
    is_new_game: bool,
) -> SlotSelectAction {
    let mut action = SlotSelectAction::None;

    ui.vertical_centered(|ui| {
        ui.add_space(40.0);

        let title = if is_new_game {
            "📁 セーブスロット選択（新規開業）"
        } else {
            "📂 セーブスロット選択（ロード）"
        };
        ui.label(
            egui::RichText::new(title)
                .size(26.0)
                .strong()
                .color(egui::Color32::from_rgb(255, 215, 0)),
        );
        ui.label(
            egui::RichText::new(if is_new_game {
                "ステップ 1/2  保存先を選ぶ"
            } else {
                "ギルドデータを選ぶ"
            })
            .size(14.0)
            .strong()
            .color(egui::Color32::from_rgb(255, 215, 0)),
        );

        ui.add_space(8.0);

        let subtitle = if is_new_game {
            "新規開業するスロットを選択してください（使用済みスロットは上書きされます）"
        } else {
            "ロードするスロットを選択してください"
        };
        ui.label(
            egui::RichText::new(subtitle)
                .size(13.0)
                .color(egui::Color32::from_rgb(180, 180, 200)),
        );

        ui.add_space(24.0);
    });

    // スロット一覧を中央揃えで表示
    let card_width = 500.0;
    let available_w = ui.available_width();
    let indent = ((available_w - card_width) / 2.0).max(16.0);

    ui.horizontal(|ui| {
        ui.add_space(indent);
        ui.vertical(|ui| {
            ui.set_max_width(card_width);

            for slot_num in 1..=SAVE_SLOT_COUNT {
                let existing = slots.iter().find(|s| s.slot == slot_num);
                let is_occupied = existing.is_some();
                let is_corrupted =
                    existing.is_some_and(|slot| slot.status == SaveSlotStatus::Corrupted);

                // ロード画面では空スロットはスキップ
                if !is_new_game && (!is_occupied || is_corrupted) {
                    continue;
                }

                let slot_action = render_slot_card(ui, slot_num, existing, is_new_game);
                if slot_action != SlotSelectAction::None {
                    action = slot_action;
                }

                ui.add_space(8.0);
            }

            // ロード画面でスロットが0件の場合のメッセージ
            if !is_new_game && slots.is_empty() {
                ui.label(
                    egui::RichText::new("セーブデータが存在しません。")
                        .color(egui::Color32::from_rgb(200, 100, 100)),
                );
            }
        });
    });

    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        if ui
            .button(egui::RichText::new("◀ タイトルに戻る").size(14.0))
            .clicked()
        {
            action = SlotSelectAction::Back;
        }
    });

    action
}

/// スロット1枚分のカードを描画し、クリックアクションを返す
fn render_slot_card(
    ui: &mut egui::Ui,
    slot_num: usize,
    existing: Option<&SaveSlotInfo>,
    is_new_game: bool,
) -> SlotSelectAction {
    let mut action = SlotSelectAction::None;

    let (bg_color, border_color) = if existing.is_some() {
        (
            egui::Color32::from_rgb(40, 50, 60),
            egui::Color32::from_rgb(80, 120, 160),
        )
    } else {
        (
            egui::Color32::from_rgb(30, 35, 40),
            egui::Color32::from_rgb(60, 65, 70),
        )
    };

    egui::Frame::new()
        .fill(bg_color)
        .stroke(egui::Stroke::new(1.5, border_color))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // スロット番号バッジ
                ui.label(
                    egui::RichText::new(format!("SLOT {slot_num}"))
                        .size(13.0)
                        .strong()
                        .color(egui::Color32::from_rgb(160, 180, 200)),
                );

                ui.add_space(12.0);

                if let Some(info) = existing {
                    // 使用済みスロット
                    ui.vertical(|ui| {
                        if info.status == SaveSlotStatus::Corrupted {
                            ui.colored_label(
                                egui::Color32::from_rgb(255, 100, 100),
                                "⚠ 破損・読込不能のセーブデータ",
                            );
                            if ui.small_button("破損スロットを削除").clicked() {
                                action = SlotSelectAction::DeleteCorrupted(slot_num);
                            }
                            return;
                        }
                        ui.label(
                            egui::RichText::new(format!("🏰 {}", info.guild_name))
                                .size(15.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("👤 {}", info.master_name))
                                    .size(12.0)
                                    .color(egui::Color32::from_rgb(200, 200, 200)),
                            );
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!("📍 {}", info.location))
                                    .size(12.0)
                                    .color(egui::Color32::from_rgb(200, 200, 200)),
                            );
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!("📅 {}日目", info.day))
                                    .size(12.0)
                                    .color(egui::Color32::from_rgb(200, 200, 200)),
                            );
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!(
                                    "🏅 {}",
                                    rank_display_label(&info.guild_rank)
                                ))
                                .size(12.0)
                                .color(egui::Color32::from_rgb(255, 215, 100)),
                            );
                        });
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (btn_label, btn_color) = if is_new_game {
                            ("上書き開業", egui::Color32::from_rgb(200, 80, 60))
                        } else {
                            ("ロード", egui::Color32::from_rgb(60, 140, 200))
                        };
                        let btn = egui::Button::new(
                            egui::RichText::new(btn_label)
                                .size(13.0)
                                .color(btn_color)
                                .strong(),
                        )
                        .min_size(egui::vec2(90.0, 32.0));
                        if ui.add(btn).clicked() {
                            action = SlotSelectAction::SelectSlot(slot_num);
                        }
                    });
                } else {
                    // 空スロット（新規開業用）
                    ui.label(
                        egui::RichText::new("（空き）")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(120, 130, 140)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = egui::Button::new(
                            egui::RichText::new("このスロットを使用")
                                .size(13.0)
                                .color(egui::Color32::from_rgb(100, 200, 100))
                                .strong(),
                        )
                        .min_size(egui::vec2(130.0, 32.0));
                        if ui.add(btn).clicked() {
                            action = SlotSelectAction::SelectSlot(slot_num);
                        }
                    });
                }
            });
        });

    action
}
