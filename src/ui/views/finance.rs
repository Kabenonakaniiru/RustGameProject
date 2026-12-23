use crate::core::GameState;
use crate::core::finance::{LedgerKind, MonthlySummary, build_monthly_summaries};
use eframe::egui;

pub fn render(ui: &mut egui::Ui, state: &GameState) {
    ui.heading("📊 ギルド収支台帳・経営レポート");
    ui.separator();

    // ─── 累計サマリーカード ────────────────────────────────────────────────
    let breakdown = state.ledger_breakdown();
    let total_income = breakdown.total_income();
    let total_expense = breakdown.total_expense();
    let net_profit = breakdown.net();

    ui.horizontal_wrapped(|ui| {
        summary_card(
            ui,
            "💰 総収入（累計）",
            &format!("+{total_income} G"),
            egui::Color32::from_rgb(100, 220, 100),
        );
        summary_card(
            ui,
            "🔻 総支出（累計）",
            &format!("-{total_expense} G"),
            egui::Color32::from_rgb(255, 120, 120),
        );
        let net_color = if net_profit >= 0 {
            egui::Color32::from_rgb(80, 200, 255)
        } else {
            egui::Color32::from_rgb(255, 80, 80)
        };
        summary_card(
            ui,
            "📈 純利益（損益）",
            &format!(
                "{}{} G ({})",
                if net_profit >= 0 { "+" } else { "" },
                net_profit,
                if net_profit >= 0 { "黒字" } else { "赤字" }
            ),
            net_color,
        );
    });

    ui.add_space(10.0);

    let summaries = build_monthly_summaries(&state.ledger);

    if summaries.is_empty() && total_income == 0 && total_expense == 0 {
        ui.colored_label(
            egui::Color32::GRAY,
            "まだ収支データがありません。翌日以降に記録が蓄積されます。",
        );
        return;
    }

    if !summaries.is_empty() {
        // ─── 月次収支棒グラフ ──────────────────────────────────────────────────
        ui.label(egui::RichText::new("📊 月次収支グラフ").strong());
        ui.add_space(4.0);
        render_bar_chart(ui, &summaries);
        ui.add_space(10.0);

        // ─── 月次内訳テーブル ──────────────────────────────────────────────────
        ui.collapsing("📋 月次収支一覧（詳細）", |ui| {
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    egui::Grid::new("monthly_table")
                        .striped(true)
                        .min_col_width(90.0)
                        .show(ui, |ui| {
                            // ヘッダー行
                            ui.strong("月");
                            ui.strong("手数料");
                            ui.strong("素材売却");
                            ui.strong("収入計");
                            ui.strong("固定経費");
                            ui.strong("上納金");
                            ui.strong("設備投資");
                            ui.strong("支出計");
                            ui.strong("純損益");
                            ui.end_row();

                            for s in &summaries {
                                ui.label(format!("{}月", s.month));
                                ui.colored_label(
                                    egui::Color32::from_rgb(100, 220, 100),
                                    format!("+{} G", s.commission),
                                );
                                ui.colored_label(
                                    egui::Color32::from_rgb(100, 220, 100),
                                    format!("+{} G", s.sales_revenue),
                                );
                                ui.strong(format!("+{} G", s.total_income()));
                                ui.colored_label(
                                    egui::Color32::from_rgb(255, 120, 120),
                                    format!("-{} G", s.daily_expense),
                                );
                                ui.colored_label(
                                    egui::Color32::from_rgb(255, 160, 80),
                                    format!("-{} G", s.tribute),
                                );
                                ui.colored_label(
                                    egui::Color32::from_rgb(220, 140, 100),
                                    format!("-{} G", s.facility_investment),
                                );
                                ui.strong(format!("-{} G", s.total_expense()));

                                let net = s.net();
                                let color = if net >= 0 {
                                    egui::Color32::from_rgb(80, 200, 255)
                                } else {
                                    egui::Color32::from_rgb(255, 80, 80)
                                };
                                ui.colored_label(
                                    color,
                                    format!("{}{} G", if net >= 0 { "+" } else { "" }, net),
                                );
                                ui.end_row();
                            }
                        });
                });
        });

        ui.add_space(8.0);
    }

    // ─── 収支内訳（全期間・累計）テーブル ────────────────────────────────
    ui.collapsing("📝 収支内訳（全期間・累計）", |ui| {
        egui::Grid::new("total_breakdown_grid")
            .striped(true)
            .min_col_width(200.0)
            .show(ui, |ui| {
                ui.strong("項目");
                ui.strong("金額");
                ui.end_row();

                let breakdown_items = [
                    (LedgerKind::Commission, breakdown.commission),
                    (LedgerKind::SalesRevenue, breakdown.sales_revenue),
                    (LedgerKind::DailyExpense, breakdown.daily_expense),
                    (LedgerKind::Tribute, breakdown.tribute),
                    (
                        LedgerKind::FacilityInvestment,
                        breakdown.facility_investment,
                    ),
                ];

                for (kind, amount) in breakdown_items {
                    let is_income = kind.is_income();
                    ui.label(format!(
                        "{} {}",
                        if is_income { "💰" } else { "🔻" },
                        kind.label()
                    ));
                    let sign = if is_income { "+" } else { "-" };
                    let color = match kind {
                        LedgerKind::Commission | LedgerKind::SalesRevenue => {
                            egui::Color32::from_rgb(100, 220, 100)
                        }
                        LedgerKind::DailyExpense => egui::Color32::from_rgb(255, 120, 120),
                        LedgerKind::Tribute => egui::Color32::from_rgb(255, 160, 80),
                        LedgerKind::FacilityInvestment => egui::Color32::from_rgb(220, 140, 100),
                    };
                    ui.colored_label(color, format!("{sign}{amount} G"));
                    ui.end_row();
                }

                ui.separator();
                ui.separator();
                ui.end_row();

                ui.strong("【純利益（損益）】");
                let net_color = if net_profit >= 0 {
                    egui::Color32::from_rgb(80, 200, 255)
                } else {
                    egui::Color32::from_rgb(255, 80, 80)
                };
                ui.colored_label(
                    net_color,
                    format!(
                        "{}{} G ({})",
                        if net_profit >= 0 { "+" } else { "" },
                        net_profit,
                        if net_profit >= 0 { "黒字" } else { "赤字" }
                    ),
                );
                ui.end_row();
            });
    });
}

// ─── グラフ描画（egui Painter 使用） ───────────────────────────────────────────

fn render_bar_chart(ui: &mut egui::Ui, summaries: &[MonthlySummary]) {
    // グラフ全体のサイズ
    let available_width = ui.available_width();
    let chart_height = 180.0_f32;
    let padding_left = 50.0_f32;
    let padding_bottom = 24.0_f32;
    let padding_top = 10.0_f32;
    let padding_right = 10.0_f32;

    let (response, painter) = ui.allocate_painter(
        egui::vec2(available_width, chart_height + padding_bottom + padding_top),
        egui::Sense::hover(),
    );
    let rect = response.rect;

    // グラフ領域
    let graph_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + padding_left, rect.top() + padding_top),
        egui::pos2(rect.right() - padding_right, rect.bottom() - padding_bottom),
    );

    // 背景
    painter.rect_filled(graph_rect, 2.0, egui::Color32::from_black_alpha(40));

    let n = summaries.len();
    if n == 0 {
        return;
    }

    // スケール: 収入・支出の最大値
    let max_income = summaries
        .iter()
        .map(MonthlySummary::total_income)
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let max_expense = summaries
        .iter()
        .map(MonthlySummary::total_expense)
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let max_val = max_income.max(max_expense);

    let graph_w = graph_rect.width();
    let graph_h = graph_rect.height();

    // 1月あたりの幅
    let slot_w = graph_w / n as f32;
    // バー幅（収入2本＋支出1本、少し余白）
    let bar_w = (slot_w * 0.75 / 3.0).max(4.0);

    let zero_y = graph_rect.bottom(); // 収入は上向き、支出も下向きで描画

    for (i, s) in summaries.iter().enumerate() {
        let slot_left = graph_rect.left() + i as f32 * slot_w;

        // 仲介手数料バー（緑）
        let commission_h = (s.commission as f32 / max_val) * graph_h;
        let commission_x = slot_left + slot_w * 0.1;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(commission_x, zero_y - commission_h),
                egui::pos2(commission_x + bar_w, zero_y),
            ),
            1.0,
            egui::Color32::from_rgb(80, 190, 110),
        );

        // 素材売却バー（水色）
        let sales_h = (s.sales_revenue as f32 / max_val) * graph_h;
        let sales_x = commission_x + bar_w + 1.0;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(sales_x, zero_y - sales_h),
                egui::pos2(sales_x + bar_w, zero_y),
            ),
            1.0,
            egui::Color32::from_rgb(50, 160, 220),
        );

        // 支出バー（赤）
        let expense_h = (s.total_expense() as f32 / max_val) * graph_h;
        let expense_x = sales_x + bar_w + 1.0;
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(expense_x, zero_y - expense_h),
                egui::pos2(expense_x + bar_w, zero_y),
            ),
            1.0,
            egui::Color32::from_rgb(220, 80, 80),
        );

        // 月ラベル
        painter.text(
            egui::pos2(
                slot_left + slot_w / 2.0,
                rect.bottom() - padding_bottom + 4.0,
            ),
            egui::Align2::CENTER_TOP,
            format!("{}月", s.month),
            egui::FontId::proportional(10.0),
            egui::Color32::GRAY,
        );
    }

    // ゼロライン
    painter.line_segment(
        [
            egui::pos2(graph_rect.left(), graph_rect.bottom()),
            egui::pos2(graph_rect.right(), graph_rect.bottom()),
        ],
        egui::Stroke::new(1.0, egui::Color32::from_gray(100)),
    );

    // 凡例
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        legend_item(ui, "仲介手数料", egui::Color32::from_rgb(80, 190, 110));
        legend_item(ui, "素材売却", egui::Color32::from_rgb(50, 160, 220));
        legend_item(ui, "支出合計", egui::Color32::from_rgb(220, 80, 80));
    });
}

fn legend_item(ui: &mut egui::Ui, label: &str, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 2.0, color);
    ui.label(egui::RichText::new(label).small());
    ui.add_space(8.0);
}

fn summary_card(ui: &mut egui::Ui, title: &str, value: &str, color: egui::Color32) {
    egui::Frame::new()
        .fill(egui::Color32::from_black_alpha(60))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_min_width(160.0);
            ui.label(
                egui::RichText::new(title)
                    .small()
                    .color(egui::Color32::GRAY),
            );
            ui.colored_label(color, egui::RichText::new(value).heading());
        });
}
