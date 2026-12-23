use rand::Rng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

// ─── Staff ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaffRole {
    Reception,
    Appraiser,
    Accountant,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Staff {
    pub name: String,
    pub role: String,
    pub salary: i64, // 日給
}

impl Staff {
    pub fn new(name: impl Into<String>, role: impl Into<String>, salary: i64) -> Self {
        Self {
            name: name.into(),
            role: role.into(),
            salary,
        }
    }

    #[must_use]
    pub fn role_kind(&self) -> StaffRole {
        if self.role.contains("受付") {
            StaffRole::Reception
        } else if self.role.contains("鑑定") || self.role.contains("倉庫") {
            StaffRole::Appraiser
        } else if self.role.contains("会計") || self.role.contains("事務") {
            StaffRole::Accountant
        } else {
            StaffRole::Other
        }
    }
}

/// 候補職員を決定論的RNGで生成する。
pub fn generate_staff_candidates<R: Rng>(rng: &mut R) -> Vec<Staff> {
    const NAME_POOL: &[&str] = &["ミレア", "オリバー", "ニナ", "ルドルフ", "フェイ", "ヨナ"];
    const ROLE_POOL: &[(&str, i64)] = &[
        ("受付主任", 38),
        ("倉庫番・鑑定士", 42),
        ("事務・会計係", 36),
        ("補助受付", 28),
    ];

    let mut names: Vec<&str> = NAME_POOL.to_vec();
    names.shuffle(rng);
    (0..3)
        .map(|index| {
            let (role, base_salary) = ROLE_POOL[rng.gen_range(0..ROLE_POOL.len())];
            Staff::new(
                names[index],
                role,
                base_salary + i64::from(rng.gen_range(-3..=5)),
            )
        })
        .collect()
}

// ─── LedgerEntry ──────────────────────────────────────────────────────────────

/// 収支台帳の一行エントリ種別
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum LedgerKind {
    /// クエスト仲介手数料（収入）
    Commission,
    /// 素材・部位売却（収入）
    SalesRevenue,
    /// 月次上納金（支出）
    Tribute,
    /// 固定経費（税＋光熱費＋職員給＋教官給）（支出）
    DailyExpense,
    /// 施設設備投資（支出）
    FacilityInvestment,
}

impl LedgerKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Commission => "仲介手数料",
            Self::SalesRevenue => "素材売却",
            Self::Tribute => "上納金",
            Self::DailyExpense => "固定経費",
            Self::FacilityInvestment => "設備投資",
        }
    }

    /// 収入なら true、支出なら false
    pub const fn is_income(self) -> bool {
        matches!(self, Self::Commission | Self::SalesRevenue)
    }
}

/// 収支台帳の1レコード
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LedgerEntry {
    /// 発生日（ゲーム内日数）
    pub day: u32,
    /// 種別
    pub kind: LedgerKind,
    /// 金額（常に正値）
    pub amount: i64,
}

impl LedgerEntry {
    pub const fn new(day: u32, kind: LedgerKind, amount: i64) -> Self {
        Self { day, kind, amount }
    }
}

/// 収支台帳の全期間累計内訳
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerBreakdown {
    pub commission: i64,
    pub sales_revenue: i64,
    pub daily_expense: i64,
    pub tribute: i64,
    pub facility_investment: i64,
}

impl LedgerBreakdown {
    pub const fn total_income(&self) -> i64 {
        self.commission + self.sales_revenue
    }

    pub const fn total_expense(&self) -> i64 {
        self.daily_expense + self.tribute + self.facility_investment
    }

    pub const fn net(&self) -> i64 {
        self.total_income() - self.total_expense()
    }

    const fn record(&mut self, kind: LedgerKind, amount: i64) {
        match kind {
            LedgerKind::Commission => self.commission += amount,
            LedgerKind::SalesRevenue => self.sales_revenue += amount,
            LedgerKind::Tribute => self.tribute += amount,
            LedgerKind::DailyExpense => self.daily_expense += amount,
            LedgerKind::FacilityInvestment => self.facility_investment += amount,
        }
    }
}

/// `LedgerEntry` のスライスから種別ごとの全期間累計内訳を算出する。
///
/// `entries` が空の場合（`ledger` 導入前の旧セーブデータ互換）は、
/// フォールバック値（`fallback_commission`, `fallback_sales_revenue`, `fallback_expenses`）を用いて
/// `daily_expense = fallback_expenses`, `tribute = 0` として返す。
pub fn build_ledger_breakdown(
    entries: &[LedgerEntry],
    fallback_commission: i64,
    fallback_sales_revenue: i64,
    fallback_expenses: i64,
) -> LedgerBreakdown {
    if entries.is_empty() {
        return LedgerBreakdown {
            commission: fallback_commission,
            sales_revenue: fallback_sales_revenue,
            daily_expense: fallback_expenses,
            tribute: 0,
            facility_investment: 0,
        };
    }

    let mut breakdown = LedgerBreakdown::default();
    for entry in entries {
        breakdown.record(entry.kind, entry.amount);
    }
    breakdown
}

// ─── MonthlySummary ───────────────────────────────────────────────────────────

/// 月次サマリー（30日ひとまとめ）
#[derive(Debug, Clone, Default)]
pub struct MonthlySummary {
    /// 月番号（1-indexed）
    pub month: u32,
    pub commission: i64,
    pub sales_revenue: i64,
    pub tribute: i64,
    pub daily_expense: i64,
    pub facility_investment: i64,
}

impl MonthlySummary {
    pub const fn total_income(&self) -> i64 {
        self.commission + self.sales_revenue
    }

    pub const fn total_expense(&self) -> i64 {
        self.tribute + self.daily_expense + self.facility_investment
    }

    pub const fn net(&self) -> i64 {
        self.total_income() - self.total_expense()
    }
}

/// `LedgerEntry` のスライスから月次サマリーの一覧を生成する（月=30日周期）
pub fn build_monthly_summaries(entries: &[LedgerEntry]) -> Vec<MonthlySummary> {
    if entries.is_empty() {
        return Vec::new();
    }

    let max_day = entries.iter().map(|e| e.day).max().unwrap_or(1);
    let month_count = ((max_day - 1) / 30) + 1;

    let mut summaries: Vec<MonthlySummary> = (1..=month_count)
        .map(|m| MonthlySummary {
            month: m,
            ..Default::default()
        })
        .collect();

    for entry in entries {
        let month_idx = ((entry.day - 1) / 30) as usize;
        if let Some(s) = summaries.get_mut(month_idx) {
            match entry.kind {
                LedgerKind::Commission => s.commission += entry.amount,
                LedgerKind::SalesRevenue => s.sales_revenue += entry.amount,
                LedgerKind::Tribute => s.tribute += entry.amount,
                LedgerKind::DailyExpense => s.daily_expense += entry.amount,
                LedgerKind::FacilityInvestment => s.facility_investment += entry.amount,
            }
        }
    }

    summaries
}
