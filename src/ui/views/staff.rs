use crate::core::{FacilityType, GameState};
use eframe::egui;

enum StaffAction {
    None,
    Hire(usize),
    Dismiss(usize),
    RefreshCandidates,
    Upgrade(FacilityType),
}

pub fn render(ui: &mut egui::Ui, state: &mut GameState) {
    let mut action = StaffAction::None;
    ui.heading("👥 職員・施設・維持費管理（支出項目）");
    ui.separator();
    ui.label("ギルドの運営には日々の人件費、固定資産税、光熱費がかかります。");
    ui.add_space(8.0);

    ui.group(|ui| {
        ui.heading("🏢 固定資産・施設維持費（日額）");
        ui.horizontal(|ui| {
            ui.label("ギルド本部施設 固定資産税（日換算）:");
            ui.strong(format!("{} G / 日", state.daily_tax));
        });
        ui.horizontal(|ui| {
            ui.label("ギルド本部 光熱費・水道代:");
            ui.strong(format!("{} G / 日", state.daily_utility));
        });
    });

    ui.add_space(8.0);
    ui.group(|ui| {
        ui.heading("🏗 施設拡張");
        for (label, facility, level, detail) in [
            (
                "本拠点",
                FacilityType::Headquarters,
                state.facility_levels.headquarters,
                format!(
                    "部隊上限 {}・部隊人数上限 {}",
                    state.party_limit(),
                    state.party_member_limit()
                ),
            ),
            (
                "訓練所",
                FacilityType::TrainingDojo,
                state.facility_levels.training_dojo,
                format!("訓練生受入枠 {}", state.trainee_limit()),
            ),
            (
                "倉庫",
                FacilityType::Warehouse,
                state.facility_levels.warehouse,
                format!("在庫枠 {}", state.warehouse_capacity()),
            ),
        ] {
            ui.horizontal(|ui| {
                ui.label(format!("{label} Lv.{level}"));
                ui.label(detail);
                let cost = state.facility_upgrade_cost(facility);
                if level >= 5 {
                    ui.label("最大レベル");
                } else if ui
                    .button(format!("拡張（{cost} G）"))
                    .on_disabled_hover_text("所持金または最大レベルを確認してください")
                    .clicked()
                {
                    action = StaffAction::Upgrade(facility);
                }
            });
        }
        ui.label(format!(
            "施設維持費加算: {} G / 日",
            state.facility_levels.daily_cost()
        ));
    });

    ui.add_space(8.0);

    ui.group(|ui| {
        ui.heading("👤 雇用職員一覧（人件費）");
        egui::Grid::new("staff_grid")
            .striped(true)
            .min_col_width(120.0)
            .show(ui, |ui| {
                ui.strong("職員名");
                ui.strong("役職");
                ui.strong("日給");
                ui.strong("実効");
                ui.end_row();

                for staff in &state.staff_list {
                    ui.label(&staff.name);
                    ui.label(&staff.role);
                    ui.label(format!("{} G / 日", staff.salary));
                    let effect = match staff.role_kind() {
                        crate::core::StaffRole::Reception => "クエスト枠 +2・志願確率 +10%",
                        crate::core::StaffRole::Appraiser => "売却額 +5%",
                        crate::core::StaffRole::Accountant => "固定費・上納金を最大20%・30%軽減",
                        crate::core::StaffRole::Other => "ギルド効果なし",
                    };
                    ui.label(effect);
                    if ui.small_button("解雇").clicked()
                        && let Some(index) =
                            state.staff_list.iter().position(|s| s.name == staff.name)
                    {
                        action = StaffAction::Dismiss(index);
                    }
                    ui.end_row();
                }
            });

        ui.add_space(4.0);
        ui.label(format!(
            "職員人件費 合計: {} G / 日",
            state.daily_staff_salary()
        ));
    });

    ui.add_space(8.0);
    ui.group(|ui| {
        ui.heading("🧑‍💼 採用候補");
        for (index, candidate) in state.pending_staff_candidates.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{}（{}・{} G / 日）",
                    candidate.name, candidate.role, candidate.salary
                ));
                if ui.small_button("雇用").clicked() {
                    action = StaffAction::Hire(index);
                }
            });
        }
        if ui.button("採用候補を更新").clicked() {
            action = StaffAction::RefreshCandidates;
        }
    });

    ui.add_space(8.0);
    ui.colored_label(
        egui::Color32::from_rgb(255, 120, 120),
        format!(
            "1日あたりの固定経費総計: {} G（毎日の日付変更時に自動引き落とし）",
            state.daily_total_expenses()
        ),
    );

    match action {
        StaffAction::Hire(index) => {
            if let Err(error) = state.hire_staff(index) {
                state.add_log(format!("【エラー】職員採用失敗: {error}"));
            }
        }
        StaffAction::Dismiss(index) => {
            if let Err(error) = state.dismiss_staff(index) {
                state.add_log(format!("【エラー】職員解雇失敗: {error}"));
            }
        }
        StaffAction::RefreshCandidates => state.refresh_staff_candidates(),
        StaffAction::Upgrade(facility) => {
            if let Err(error) = state.upgrade_facility(facility) {
                state.add_log(format!("【エラー】施設拡張失敗: {error}"));
            }
        }
        StaffAction::None => {}
    }
}
