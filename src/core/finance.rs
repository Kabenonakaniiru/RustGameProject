use serde::{Deserialize, Serialize};

// ─── Staff ────────────────────────────────────────────────────────────────────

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
}

impl LedgerKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Commission => "仲介手数料",
            Self::SalesRevenue => "素材売却",
            Self::Tribute => "上納金",
            Self::DailyExpense => "固定経費",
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
}

impl MonthlySummary {
    pub const fn total_income(&self) -> i64 {
        self.commission + self.sales_revenue
    }

    pub const fn total_expense(&self) -> i64 {
        self.tribute + self.daily_expense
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
        .map(|m| MonthlySummary { month: m, ..Default::default() })
        .collect();

    for entry in entries {
        let month_idx = ((entry.day - 1) / 30) as usize;
        if let Some(s) = summaries.get_mut(month_idx) {
            match entry.kind {
                LedgerKind::Commission => s.commission += entry.amount,
                LedgerKind::SalesRevenue => s.sales_revenue += entry.amount,
                LedgerKind::Tribute => s.tribute += entry.amount,
                LedgerKind::DailyExpense => s.daily_expense += entry.amount,
            }
        }
    }

    summaries
}
