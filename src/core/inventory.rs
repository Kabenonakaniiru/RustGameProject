use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 市場相場の変動対象となるアイテムカテゴリ一覧（決定論的RNGの反復順を保証）
pub const MARKET_CATEGORIES: &[&str] = &[
    "魔物部位",
    "毛皮・皮革",
    "魔導素材",
    "古代遺物",
    "薬草・植物",
    "鉱石・金属",
    "交易品",
    "貴重品",
];

/// 市場相場倍率の下限（70%）
pub const MIN_MARKET_MULTIPLIER: f64 = 0.70;
/// 市場相場倍率の上限（145%）
pub const MAX_MARKET_MULTIPLIER: f64 = 1.45;

/// 市場相場の騰落トレンド区分
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketTrend {
    /// 高騰（120%以上）
    Surge,
    /// 好調（108%〜119%）
    High,
    /// 平常（93%〜107%）
    Normal,
    /// 軟調（82%〜92%）
    Low,
    /// 低迷（81%以下）
    Slump,
}

impl MarketTrend {
    /// 倍率から相場トレンド区分を判定する
    pub fn from_multiplier(multiplier: f64) -> Self {
        if multiplier >= 1.20 {
            Self::Surge
        } else if multiplier >= 1.08 {
            Self::High
        } else if multiplier >= 0.93 {
            Self::Normal
        } else if multiplier >= 0.82 {
            Self::Low
        } else {
            Self::Slump
        }
    }

    /// UI表示用のトレンドラベル
    pub const fn label(self) -> &'static str {
        match self {
            Self::Surge => "高騰",
            Self::High => "好調",
            Self::Normal => "平常",
            Self::Low => "軟調",
            Self::Slump => "低迷",
        }
    }
}

/// 全カテゴリの市場相場倍率を初期値（1.00 = 平常）で生成する
pub fn default_market_multipliers() -> HashMap<String, f64> {
    MARKET_CATEGORIES
        .iter()
        .map(|&cat| (cat.to_string(), 1.0))
        .collect()
}

/// カテゴリ別の市場相場倍率を取得する（未登録カテゴリは 1.0 を返す）
pub fn category_multiplier<S: std::hash::BuildHasher>(
    multipliers: &HashMap<String, f64, S>,
    category: &str,
) -> f64 {
    multipliers.get(category).copied().unwrap_or(1.0)
}

/// 市場相場を1日分緩やかに変動させる（平均 1.0 への回帰付きランダムウォーク）
pub fn fluctuate_market_multipliers<R: Rng, S: std::hash::BuildHasher>(
    multipliers: &mut HashMap<String, f64, S>,
    rng: &mut R,
) {
    for &cat in MARKET_CATEGORIES {
        multipliers.entry(cat.to_string()).or_insert(1.0);
    }

    // HashMap の反復順序に依存せず決定論的に乱数を消費するためキーをソートする
    let mut keys: Vec<String> = multipliers.keys().cloned().collect();
    keys.sort();

    for key in keys {
        let current = multipliers.get(&key).copied().unwrap_or(1.0);
        let reversion = (1.0 - current) * 0.12;
        let delta = (f64::from(rng.gen_range(-60..=60)) / 1000.0) + reversion;
        let rounded = ((current + delta) * 100.0).round() / 100.0;
        let next = rounded.clamp(MIN_MARKET_MULTIPLIER, MAX_MARKET_MULTIPLIER);
        multipliers.insert(key, next);
    }
}

/// ギルド倉庫に保管される戦利品アイテム
///
/// 買取・利益計算の仕様:
/// - クエスト戦利品は委託買取精算（冒険者報酬側で仕入精算完結）として入庫され、`buy_price` は
///   ギルド帳簿上の買取査定基準単価（原価指標）を表す。
/// - `market_price` は平常相場（1.00倍）における基準売却単価。
/// - 実際の市場売却時はカテゴリ別相場倍率を掛けた `effective_market_price` が売上（`SalesRevenue`）となり、
///   `effective_unit_profit`（実売却価格 − 買取査定単価）で高騰/暴落の売買損益を評価する。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InventoryItem {
    pub name: String,
    pub category: String,
    pub count: u32,
    pub buy_price: i64,    // 冒険者から買い取った基準単価（原価指標）
    pub market_price: i64, // 市場への基準売却単価（相場1.00倍時）
}

impl InventoryItem {
    pub fn new(
        name: impl Into<String>,
        category: impl Into<String>,
        count: u32,
        buy_price: i64,
        market_price: i64,
    ) -> Self {
        Self {
            name: name.into(),
            category: category.into(),
            count,
            buy_price,
            market_price,
        }
    }

    /// 基準相場（1.00倍）における1個あたりの見込利益
    pub const fn unit_profit(&self) -> i64 {
        self.market_price - self.buy_price
    }

    /// 基準相場（1.00倍）における在庫全体の市場売却額
    pub const fn total_market_value(&self) -> i64 {
        self.market_price * (self.count as i64)
    }

    /// 指定された市場相場倍率を反映した実売却単価（最低 1G）
    pub fn effective_market_price(&self, multiplier: f64) -> i64 {
        ((self.market_price as f64) * multiplier).round().max(1.0) as i64
    }

    /// 指定された市場相場倍率を反映した1個あたりの見込損益（原価割れ時は負値）
    pub fn effective_unit_profit(&self, multiplier: f64) -> i64 {
        self.effective_market_price(multiplier) - self.buy_price
    }

    /// 指定された市場相場倍率を反映した在庫全体の実売却見込額
    pub fn effective_total_value(&self, multiplier: f64) -> i64 {
        self.effective_market_price(multiplier) * i64::from(self.count)
    }

    /// 在庫全体の買取査定原価合計
    pub const fn total_buy_cost(&self) -> i64 {
        self.buy_price * (self.count as i64)
    }

    /// 指定された市場相場倍率を反映した在庫全体の見込損益合計
    pub fn effective_total_profit(&self, multiplier: f64) -> i64 {
        self.effective_total_value(multiplier) - self.total_buy_cost()
    }
}

/// 倉庫在庫全体の相場評価サマリー
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InventoryValuation {
    pub total_item_count: u32,
    pub total_buy_cost: i64,
    pub total_base_value: i64,
    pub total_effective_value: i64,
    pub total_expected_profit: i64,
}

/// 在庫リストと現在相場係数マップから在庫全体の評価サマリーを算出する
pub fn evaluate_inventory<S: std::hash::BuildHasher>(
    inventory: &[InventoryItem],
    multipliers: &HashMap<String, f64, S>,
) -> InventoryValuation {
    let mut valuation = InventoryValuation::default();
    for item in inventory {
        let mult = category_multiplier(multipliers, &item.category);
        valuation.total_item_count = valuation.total_item_count.saturating_add(item.count);
        valuation.total_buy_cost += item.total_buy_cost();
        valuation.total_base_value += item.total_market_value();
        valuation.total_effective_value += item.effective_total_value(mult);
        valuation.total_expected_profit += item.effective_total_profit(mult);
    }
    valuation
}

/// 在庫へアイテムを入庫する（同一品名・同一カテゴリが既存なら数量合算＆加重平均単価でスタック統合）
pub fn add_or_merge_inventory_item(inventory: &mut Vec<InventoryItem>, item: InventoryItem) {
    add_or_merge_inventory_item_with_capacity(inventory, item, usize::MAX);
}

/// 倉庫スタック枠を考慮してアイテムを入庫する。
pub fn add_or_merge_inventory_item_with_capacity(
    inventory: &mut Vec<InventoryItem>,
    item: InventoryItem,
    capacity: usize,
) -> bool {
    if item.count == 0 {
        return true;
    }

    if let Some(existing) = inventory
        .iter_mut()
        .find(|e| e.name == item.name && e.category == item.category)
    {
        let old_count = i64::from(existing.count);
        let add_count = i64::from(item.count);
        let sum_count = old_count + add_count;

        let avg_buy = ((existing.buy_price * old_count + item.buy_price * add_count) as f64
            / sum_count as f64)
            .round() as i64;
        let avg_market = ((existing.market_price * old_count + item.market_price * add_count)
            as f64
            / sum_count as f64)
            .round() as i64;

        existing.count = existing.count.saturating_add(item.count);
        existing.buy_price = avg_buy.max(1);
        existing.market_price = avg_market.max(1);
        return true;
    }
    if inventory.len() >= capacity {
        return false;
    }
    inventory.push(item);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand_pcg::Pcg64;

    #[test]
    fn test_add_or_merge_inventory_item_stacks_and_averages() {
        let mut inventory = vec![InventoryItem::new("ゴブリンの爪", "魔物部位", 2, 20, 50)];

        // 同名・同カテゴリを追加 → スタック統合＆数量加重平均単価
        add_or_merge_inventory_item(
            &mut inventory,
            InventoryItem::new("ゴブリンの爪", "魔物部位", 3, 30, 70),
        );

        assert_eq!(inventory.len(), 1);
        assert_eq!(inventory[0].count, 5);
        // (20*2 + 30*3) / 5 = 26
        assert_eq!(inventory[0].buy_price, 26);
        // (50*2 + 70*3) / 5 = 62
        assert_eq!(inventory[0].market_price, 62);

        // 別名アイテムは新規行として追加
        add_or_merge_inventory_item(
            &mut inventory,
            InventoryItem::new("魔猪の牙", "魔物部位", 4, 25, 58),
        );
        assert_eq!(inventory.len(), 2);

        // 個数0の入庫は無視される
        add_or_merge_inventory_item(
            &mut inventory,
            InventoryItem::new("ゴブリンの爪", "魔物部位", 0, 100, 200),
        );
        assert_eq!(inventory[0].count, 5);
    }

    #[test]
    fn test_fluctuate_market_multipliers_stays_within_bounds_and_deterministic() {
        let mut m1 = default_market_multipliers();
        let mut m2 = default_market_multipliers();
        let mut rng1 = Pcg64::seed_from_u64(999);
        let mut rng2 = Pcg64::seed_from_u64(999);

        for _ in 0..30 {
            fluctuate_market_multipliers(&mut m1, &mut rng1);
            fluctuate_market_multipliers(&mut m2, &mut rng2);
        }

        assert_eq!(m1, m2);
        for &cat in MARKET_CATEGORIES {
            let mult = m1[cat];
            assert!(
                (MIN_MARKET_MULTIPLIER..=MAX_MARKET_MULTIPLIER).contains(&mult),
                "{cat} multiplier {mult} out of bounds"
            );
        }
        // 30日経過すれば少なくともいずれかのカテゴリが初期値1.0から変動している
        assert!(
            MARKET_CATEGORIES
                .iter()
                .any(|&cat| (m1[cat] - 1.0).abs() > f64::EPSILON)
        );
    }

    #[test]
    fn test_effective_prices_and_valuation_consistency() {
        let mut multipliers = default_market_multipliers();
        multipliers.insert("魔物部位".to_string(), 1.30); // 高騰
        multipliers.insert("薬草・植物".to_string(), 0.70); // 低迷

        let claw = InventoryItem::new("ゴブリンの爪", "魔物部位", 4, 30, 60);
        let herb = InventoryItem::new("薬草", "薬草・植物", 5, 40, 50);
        // 高騰時: 60 * 1.30 = 78G, unit_profit = 78 - 30 = +48G
        assert_eq!(claw.effective_market_price(1.30), 78);
        assert_eq!(claw.effective_unit_profit(1.30), 48);
        // 低迷時: 50 * 0.70 = 35G, unit_profit = 35 - 40 = -5G（原価割れ）
        assert_eq!(herb.effective_market_price(0.70), 35);
        assert_eq!(herb.effective_unit_profit(0.70), -5);

        let valuation = evaluate_inventory(&[claw, herb], &multipliers);
        assert_eq!(valuation.total_item_count, 9);
        assert_eq!(valuation.total_buy_cost, 4 * 30 + 5 * 40); // 320
        assert_eq!(valuation.total_base_value, 4 * 60 + 5 * 50); // 490
        assert_eq!(valuation.total_effective_value, 4 * 78 + 5 * 35); // 487
        assert_eq!(
            valuation.total_expected_profit,
            valuation.total_effective_value - valuation.total_buy_cost
        );
    }
}
