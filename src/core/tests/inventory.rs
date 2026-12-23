use super::*;
use crate::core::inventory;

#[test]
fn test_inventory_capacity_rejects_new_stack_but_merges_existing() {
    let mut inventory = vec![InventoryItem::new("ゴブリンの爪", "魔物部位", 2, 20, 50)];
    assert!(inventory::add_or_merge_inventory_item_with_capacity(
        &mut inventory,
        InventoryItem::new("ゴブリンの爪", "魔物部位", 3, 30, 70),
        1,
    ));
    assert_eq!(inventory[0].count, 5);

    assert!(!inventory::add_or_merge_inventory_item_with_capacity(
        &mut inventory,
        InventoryItem::new("魔石", "魔導素材", 1, 20, 40),
        1,
    ));
    assert_eq!(inventory.len(), 1);
}

#[test]
fn test_sell_single_and_all_items() {
    let mut state = GameState::new_default();
    state.staff_list.clear();
    let initial_gold = state.gold;
    let target_item = state.inventory[0].clone();
    let initial_count = target_item.count;

    let revenue = state.sell_item(0).expect("Item should exist");
    assert_eq!(revenue, target_item.market_price);
    assert_eq!(state.gold, initial_gold + revenue);
    assert_eq!(state.inventory[0].count, initial_count - 1);

    let total_earn = state.sell_all_items();
    assert!(total_earn > 0);
    assert!(state.inventory.is_empty());
}

#[test]
fn test_market_fluctuation_and_multiplier_sell_pricing() {
    use finance::LedgerKind;

    let mut state = GameState::new_default();
    state.staff_list.clear();
    let initial_valuation = state.inventory_valuation();
    assert_eq!(
        initial_valuation.total_effective_value,
        initial_valuation.total_base_value
    );

    // 15日経過すると市場相場が変動し、在庫評価額も基準額と変化する
    for _ in 0..15 {
        state.advance_day();
    }
    assert!(
        inventory::MARKET_CATEGORIES
            .iter()
            .any(|&cat| (state.market_multiplier(cat) - 1.0).abs() > f64::EPSILON)
    );

    // 特定の相場倍率を設定して 1個売却 と 一括売却 の金額・利益整合を検証
    state
        .market_multipliers
        .insert("魔物部位".to_string(), 1.30);
    state
        .market_multipliers
        .insert("魔導素材".to_string(), 0.75);
    state
        .market_multipliers
        .insert("薬草・植物".to_string(), 1.20);
    state
        .market_multipliers
        .insert("毛皮・皮革".to_string(), 1.00);

    // 先頭アイテム: ゴブリンの爪 (魔物部位, buy=30, market=65, count=12)
    let first_item = state.inventory[0].clone();
    let expected_unit = first_item.effective_market_price(1.30); // round(65 * 1.30) = 85
    assert_eq!(expected_unit, 85);
    assert_eq!(state.effective_item_sell_price(&first_item), expected_unit);

    let gold_before_single = state.gold;
    let single_rev = state.sell_item(0).expect("Item should exist");
    assert_eq!(single_rev, expected_unit);
    assert_eq!(state.gold, gold_before_single + expected_unit);
    assert_eq!(state.total_sales_revenue, expected_unit);

    // 残在庫の一括売却が評価サマリーと完全一致すること
    let expected_bulk = state.inventory_valuation().total_effective_value;
    let gold_before_bulk = state.gold;
    let bulk_rev = state.sell_all_items();
    assert_eq!(bulk_rev, expected_bulk);
    assert_eq!(state.gold, gold_before_bulk + expected_bulk);
    assert!(state.inventory.is_empty());

    let ledger_sales: i64 = state
        .ledger
        .iter()
        .filter(|e| e.kind == LedgerKind::SalesRevenue)
        .map(|e| e.amount)
        .sum();
    assert_eq!(ledger_sales, single_rev + bulk_rev);
    assert_eq!(state.total_sales_revenue, single_rev + bulk_rev);
}

#[test]
fn test_market_multipliers_serde_backward_compatibility() {
    let state = GameState::new_default();
    let loaded = deserialize_legacy_save(&state, |value| {
        value
            .as_object_mut()
            .expect("GameState JSON should be object")
            .remove("market_multipliers");
    });
    assert_eq!(
        loaded.market_multipliers,
        inventory::default_market_multipliers()
    );
    assert_eq!(loaded.market_trend("魔物部位"), MarketTrend::Normal);
}

#[test]
fn test_sell_item_quantity_and_sell_item_all() {
    let mut state = GameState::new_default();
    state.staff_list.clear();
    state
        .market_multipliers
        .insert("魔物部位".to_string(), 1.20);

    let initial_len = state.inventory.len();
    let item = state.inventory[0].clone();
    let expected_unit = item.effective_market_price(1.20);
    let gold_before = state.gold;

    // 3個売却
    let rev_partial = state.sell_item_quantity(0, 3).expect("Should sell 3 units");
    assert_eq!(rev_partial, expected_unit * 3);
    assert_eq!(state.inventory[0].count, item.count - 3);
    assert_eq!(state.gold, gold_before + rev_partial);

    // 残りを全数売却すると行ごと削除される
    let remaining = state.inventory[0].count;
    let rev_rest = state.sell_item_all(0).expect("Should sell remaining stack");
    assert_eq!(rev_rest, expected_unit * i64::from(remaining));
    assert_eq!(state.inventory.len(), initial_len - 1);
    assert_eq!(state.total_sales_revenue, rev_partial + rev_rest);

    // 範囲外や数量0は None
    assert_eq!(state.sell_item_quantity(999, 1), None);
    assert_eq!(state.sell_item_quantity(0, 0), None);
    assert_eq!(state.sell_item_all(999), None);
}
