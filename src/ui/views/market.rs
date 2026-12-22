use crate::core::GameState;
use crate::core::inventory::{MARKET_CATEGORIES, MarketTrend};
use eframe::egui;

/// 描画中に発生する市場操作を蓄積するためのアクション（Action パターン）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub(crate) enum MarketAction {
    SellOne(usize),
    SellStack(usize),
    SellAll,
}

impl MarketAction {
    const fn item_index(self) -> Option<usize> {
        match self {
            Self::SellOne(idx) | Self::SellStack(idx) => Some(idx),
            Self::SellAll => None,
        }
    }
}

pub fn render(ui: &mut egui::Ui, state: &mut GameState) {
    let actions = render_contents(ui, state);
    apply_market_actions(state, actions);
}

/// `&GameState` のみを参照して描画を行い、発生した操作を `MarketAction` として返す
fn render_contents(ui: &mut egui::Ui, state: &GameState) -> Vec<MarketAction> {
    let mut actions = Vec::new();

    ui.heading("📦 ギルド倉庫・戦利品売買（市場取引）");
    ui.separator();
    ui.label(
        "冒険者から買い取った魔物部位や素材を管理し、日々のカテゴリ別相場を見極めて市場へ売却します。",
    );
    ui.add_space(8.0);

    render_valuation_summary(ui, state);
    ui.add_space(8.0);

    render_market_board(ui, state);
    ui.add_space(10.0);

    render_bulk_sell_bar(ui, state, &mut actions);
    ui.add_space(8.0);

    render_inventory_table(ui, state, &mut actions);

    actions
}

fn render_valuation_summary(ui: &mut egui::Ui, state: &GameState) {
    let valuation = state.inventory_valuation();
    let estimated_total_assets = state.gold + valuation.total_effective_value;
    let market_delta = valuation.total_effective_value - valuation.total_base_value;

    ui.group(|ui| {
        ui.strong("💼 倉庫評価・総資産サマリー");
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("手元資金: {} G", state.gold));
            ui.separator();
            ui.strong(format!(
                "現在相場 在庫評価額: {} G",
                valuation.total_effective_value
            ));
            ui.separator();
            ui.strong(format!(
                "推定総資産（資金+在庫）: {estimated_total_assets} G"
            ));
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "在庫規模: {} 品目 / {} 個",
                state.inventory.len(),
                valuation.total_item_count
            ));
            ui.separator();
            ui.label(format!("買取原価計: {} G", valuation.total_buy_cost));
            ui.separator();
            ui.label(format!(
                "基準評価額 (100%): {} G",
                valuation.total_base_value
            ));
            ui.separator();
            ui.colored_label(
                profit_color(market_delta),
                format!("相場差額: {market_delta:+} G"),
            );
            ui.separator();
            ui.colored_label(
                profit_color(valuation.total_expected_profit),
                format!("見込損益計: {:+} G", valuation.total_expected_profit),
            );
        });
    });
}

fn render_market_board(ui: &mut egui::Ui, state: &GameState) {
    ui.group(|ui| {
        ui.strong("📈 本日のカテゴリ別市場相場（基準 = 100%）");
        ui.add_space(4.0);

        egui::Grid::new("market_trends_grid")
            .striped(true)
            .spacing([18.0, 4.0])
            .show(ui, |ui| {
                for (i, &category) in MARKET_CATEGORIES.iter().enumerate() {
                    let mult = state.market_multiplier(category);
                    let trend = state.market_trend(category);
                    let stock_count: u32 = state
                        .inventory
                        .iter()
                        .filter(|item| item.category == category)
                        .map(|item| item.count)
                        .sum();

                    ui.horizontal(|ui| {
                        ui.label(format!("{category}:"));
                        ui.colored_label(trend_color(trend), format_trend_badge(mult, trend));
                        if stock_count > 0 {
                            ui.small(format!("[在庫 {stock_count}]"));
                        }
                    });

                    if i % 4 == 3 {
                        ui.end_row();
                    }
                }
            });
    });
}

fn render_bulk_sell_bar(ui: &mut egui::Ui, state: &GameState, actions: &mut Vec<MarketAction>) {
    let valuation = state.inventory_valuation();
    let can_sell_all = !state.inventory.is_empty() && valuation.total_effective_value > 0;

    ui.horizontal_wrapped(|ui| {
        let button = ui
            .add_enabled(
                can_sell_all,
                egui::Button::new("💰 在庫をすべて市場に一括売却する"),
            )
            .on_hover_text("現在の市場相場を反映した価格で全在庫を一括売却します");

        if button.clicked() {
            actions.push(MarketAction::SellAll);
        }

        if !state.inventory.is_empty() {
            ui.label(format!(
                "一括売却見込: {} G（見込損益 {:+} G）",
                valuation.total_effective_value, valuation.total_expected_profit
            ));
        }
    });
}

fn render_inventory_table(ui: &mut egui::Ui, state: &GameState, actions: &mut Vec<MarketAction>) {
    if state.inventory.is_empty() {
        ui.colored_label(
            egui::Color32::GRAY,
            "現在、倉庫に在庫はありません。冒険者をクエストへ派遣して戦利品を持ち帰りましょう。",
        );
        return;
    }

    egui::Grid::new("inventory_grid")
        .striped(true)
        .min_col_width(56.0)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.strong("品名");
            ui.strong("分類");
            ui.strong("現在相場");
            ui.strong("在庫数");
            ui.strong("買取単価");
            ui.strong("基準単価");
            ui.strong("実売却単価");
            ui.strong("見込損益/個");
            ui.strong("在庫見込額");
            ui.strong("アクション");
            ui.end_row();

            for (idx, item) in state.inventory.iter().enumerate() {
                let mult = state.market_multiplier(&item.category);
                let trend = state.market_trend(&item.category);
                let effective_price = state.effective_item_sell_price(item);
                let unit_profit = item.effective_unit_profit(mult);
                let total_value = item.effective_total_value(mult);
                let total_profit = item.effective_total_profit(mult);
                let price_diff = effective_price - item.market_price;

                ui.label(&item.name);
                ui.label(&item.category);
                ui.colored_label(trend_color(trend), format_trend_badge(mult, trend));
                ui.label(format!("{} 個", item.count));
                ui.label(format!("{} G", item.buy_price));
                ui.label(format!("{} G", item.market_price));

                ui.colored_label(
                    trend_color(trend),
                    format!("{effective_price} G"),
                )
                .on_hover_text(format!(
                    "基準単価 {} G 比 {price_diff:+} G（相場 {}%）",
                    item.market_price,
                    multiplier_percent(mult),
                ));

                ui.colored_label(
                    profit_color(unit_profit),
                    format!("{unit_profit:+} G"),
                );

                ui.label(format!("{total_value} G"))
                    .on_hover_text(format!("この在庫すべて売却時の見込損益: {total_profit:+} G"));

                ui.horizontal(|ui| {
                    if ui
                        .button("1個売却")
                        .on_hover_text(format!("1個を {effective_price} G で売却します"))
                        .clicked()
                    {
                        actions.push(MarketAction::SellOne(idx));
                    }
                    if item.count > 1
                        && ui
                            .button("全数売却")
                            .on_hover_text(format!(
                                "{} 個すべてを {total_value} G（損益 {total_profit:+} G）で売却します",
                                item.count
                            ))
                            .clicked()
                    {
                        actions.push(MarketAction::SellStack(idx));
                    }
                });

                ui.end_row();
            }
        });
}

/// 蓄積された `MarketAction` を描画後に一括適用する
pub(crate) fn apply_market_actions(state: &mut GameState, mut actions: Vec<MarketAction>) {
    if actions.is_empty() {
        return;
    }

    if actions.contains(&MarketAction::SellAll) {
        state.sell_all_items();
        return;
    }

    // 複数インデックス削除が起きても後続のインデックスがずれないよう降順で適用する
    actions.sort_by_key(|a| std::cmp::Reverse(a.item_index()));

    for action in actions {
        match action {
            MarketAction::SellOne(idx) => {
                state.sell_item(idx);
            }
            MarketAction::SellStack(idx) => {
                state.sell_item_all(idx);
            }
            MarketAction::SellAll => {}
        }
    }
}

/// 市場相場倍率を基準比パーセント（整数）へ変換する
pub(crate) fn multiplier_percent(multiplier: f64) -> i64 {
    (multiplier * 100.0).round() as i64
}

/// 相場トレンドの UI 表示ラベル（矢印・トレンド名・%）を整形する
pub(crate) fn format_trend_badge(multiplier: f64, trend: MarketTrend) -> String {
    format!(
        "{} {} ({}%)",
        trend_arrow(trend),
        trend.label(),
        multiplier_percent(multiplier)
    )
}

const fn trend_arrow(trend: MarketTrend) -> &'static str {
    match trend {
        MarketTrend::Surge => "▲▲",
        MarketTrend::High => "▲",
        MarketTrend::Normal => "―",
        MarketTrend::Low => "▼",
        MarketTrend::Slump => "▼▼",
    }
}

const fn trend_color(trend: MarketTrend) -> egui::Color32 {
    match trend {
        MarketTrend::Surge => egui::Color32::from_rgb(90, 235, 120),
        MarketTrend::High => egui::Color32::from_rgb(150, 220, 110),
        MarketTrend::Normal => egui::Color32::from_rgb(200, 200, 190),
        MarketTrend::Low => egui::Color32::from_rgb(245, 175, 90),
        MarketTrend::Slump => egui::Color32::from_rgb(255, 100, 100),
    }
}

const fn profit_color(amount: i64) -> egui::Color32 {
    if amount > 0 {
        egui::Color32::from_rgb(100, 220, 100)
    } else if amount < 0 {
        egui::Color32::from_rgb(255, 100, 100)
    } else {
        egui::Color32::from_rgb(180, 180, 180)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trend_badge_and_colors() {
        assert_eq!(multiplier_percent(1.30), 130);
        assert_eq!(
            format_trend_badge(1.30, MarketTrend::Surge),
            "▲▲ 高騰 (130%)"
        );
        assert_eq!(
            format_trend_badge(1.00, MarketTrend::Normal),
            "― 平常 (100%)"
        );
        assert_eq!(
            format_trend_badge(0.75, MarketTrend::Slump),
            "▼▼ 低迷 (75%)"
        );
        assert_ne!(
            trend_color(MarketTrend::Surge),
            trend_color(MarketTrend::Slump)
        );
        assert_ne!(profit_color(10), profit_color(-10));
    }

    #[test]
    fn test_apply_market_actions_sell_one_stack_and_all() {
        let mut state = GameState::new_default();
        state.staff_list.clear();
        state
            .market_multipliers
            .insert("魔物部位".to_string(), 1.30);
        state
            .market_multipliers
            .insert("魔導素材".to_string(), 0.80);

        let initial_len = state.inventory.len();
        assert!(initial_len >= 2);
        let first_count = state.inventory[0].count;
        let first_unit = state.effective_item_sell_price(&state.inventory[0]);
        let second_total = state.inventory[1]
            .effective_total_value(state.market_multiplier(&state.inventory[1].category));

        let gold_before = state.gold;
        // 複数操作を同一フレームで適用してもインデックスずれなく処理されること
        apply_market_actions(
            &mut state,
            vec![MarketAction::SellOne(0), MarketAction::SellStack(1)],
        );

        assert_eq!(state.gold, gold_before + first_unit + second_total);
        assert_eq!(state.inventory.len(), initial_len - 1);
        assert_eq!(state.inventory[0].count, first_count - 1);

        // 一括売却アクションが残在庫をすべて清算すること
        let remaining_val = state.inventory_valuation().total_effective_value;
        let gold_before_all = state.gold;
        apply_market_actions(&mut state, vec![MarketAction::SellAll]);
        assert_eq!(state.gold, gold_before_all + remaining_val);
        assert!(state.inventory.is_empty());
    }
}
