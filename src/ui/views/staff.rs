use crate::core::GameState;
use eframe::egui;

enum StaffAction {
    None,
    Hire(usize),
    Dismiss(usize),
    RefreshCandidates,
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
        ui.heading("👤 雇用職員一覧（人件費）");
        egui::Grid::new("staff_grid")
            .striped(true)
            .min_col_width(120.0)
            .show(ui, |ui| {
                ui.strong("職員名");
                ui.strong("役職");
                ui.strong("日給");
                ui.end_row();

                for staff in &state.staff_list {
                    ui.label(&staff.name);
                    ui.label(&staff.role);
                    ui.label(format!("{} G / 日", staff.salary));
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
        StaffAction::None => {}
    }
}
