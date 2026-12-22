use super::guild_rank::GuildRank;
use serde::{Deserialize, Serialize};

/// 月次監査の判定期間（日数）
pub const AUDIT_PERIOD_DAYS: u32 = 30;
/// ゲームオーバーまでの連続未達上限
pub const MAX_CONSECUTIVE_FAILURES: u32 = 3;
/// 保持する監査履歴の最大件数
pub const MAX_AUDIT_HISTORY: usize = 5;

/// 月次監査の判定結果
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuditResult {
    /// 合格（上納金支払い・実績達成）
    Pass,
    /// 警告（条件ギリギリ、または部分的に未達）
    Warning,
    /// 未達（上納金不足または実績不足）
    Fail,
}

impl AuditResult {
    pub const fn display_name(&self) -> &'static str {
        match self {
            Self::Pass => "合格",
            Self::Warning => "警告",
            Self::Fail => "未達",
        }
    }
}

/// 月次監査の詳細レポート
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditReport {
    pub result: AuditResult,
    pub audit_day: u32,
    pub tribute_required: i64,
    pub tribute_paid: i64,
    pub quests_required: u32,
    pub quests_completed: u32,
    pub consecutive_failures: u32,
    pub message: String,
}

/// 月次監査の状態管理
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MonthlyAudit {
    /// 前回監査日
    pub last_audit_day: u32,
    /// 今期のクエスト完了数（期間中にリセット）
    pub quests_completed_this_period: u32,
    /// 連続未達回数
    pub consecutive_failures: u32,
    /// 監査履歴（直近5件）
    pub history: Vec<AuditReport>,
}

impl Default for MonthlyAudit {
    fn default() -> Self {
        Self::new()
    }
}

impl MonthlyAudit {
    pub const fn new() -> Self {
        Self {
            last_audit_day: 0,
            quests_completed_this_period: 0,
            consecutive_failures: 0,
            history: Vec::new(),
        }
    }

    /// クエスト完了を記録（期間中の累計）
    pub const fn record_quest_completion(&mut self) {
        self.quests_completed_this_period += 1;
    }

    /// 監査が必要かチェック（30日周期）
    pub const fn is_audit_due(&self, current_day: u32) -> bool {
        // 初回は30日目、以降30日ごと
        current_day > 0 && current_day >= self.last_audit_day + AUDIT_PERIOD_DAYS
    }

    /// 月次監査を実行し、結果を返す
    ///
    /// - `current_day`: 現在の経過日数
    /// - `guild_rank`: 現在のギルドランク
    /// - `current_gold`: 現在の所持金
    ///
    /// 返却: (AuditReport, 実際に徴収された上納金額)
    pub fn execute_audit(
        &mut self,
        current_day: u32,
        guild_rank: GuildRank,
        current_gold: i64,
    ) -> AuditReport {
        self.execute_audit_with_tribute(
            current_day,
            guild_rank,
            current_gold,
            guild_rank.monthly_tribute(),
        )
    }

    pub fn execute_audit_with_tribute(
        &mut self,
        current_day: u32,
        guild_rank: GuildRank,
        current_gold: i64,
        tribute_required: i64,
    ) -> AuditReport {
        let quests_required = guild_rank.monthly_quest_requirement();
        let quests_done = self.quests_completed_this_period;

        // 上納金チェック
        let can_pay_tribute = current_gold >= tribute_required;

        // クエスト実績チェック
        let quests_met = quests_done >= quests_required;

        // 判定
        let (result, tribute_paid, message) = if can_pay_tribute && quests_met {
            // 完全合格
            self.consecutive_failures = 0;
            (
                AuditResult::Pass,
                tribute_required,
                format!(
                    "【月次監査・合格】上納金 {tribute_required}G を冒険者連盟に納付。クエスト実績 {quests_done}/{quests_required} 件達成。引き続き良好な運営を期待します。"
                ),
            )
        } else if can_pay_tribute && !quests_met && quests_done > 0 {
            // 上納金は払えるがクエスト実績不足（部分達成 → 警告）
            self.consecutive_failures += 1;
            (
                AuditResult::Warning,
                tribute_required,
                format!(
                    "【月次監査・警告】上納金 {}G は納付済みですが、クエスト実績が不足しています（{}/{} 件）。連続未達: {}回",
                    tribute_required, quests_done, quests_required, self.consecutive_failures
                ),
            )
        } else {
            // 上納金不足または実績ゼロ → 未達
            self.consecutive_failures += 1;
            let actual_paid = if can_pay_tribute {
                tribute_required
            } else {
                current_gold.max(0)
            };
            (
                AuditResult::Fail,
                actual_paid,
                format!(
                    "【月次監査・未達】上納金 {}G 中 {}G のみ納付。クエスト実績 {}/{} 件。連続未達: {}回目！",
                    tribute_required,
                    actual_paid,
                    quests_done,
                    quests_required,
                    self.consecutive_failures
                ),
            )
        };

        let report = AuditReport {
            result,
            audit_day: current_day,
            tribute_required,
            tribute_paid,
            quests_required,
            quests_completed: quests_done,
            consecutive_failures: self.consecutive_failures,
            message,
        };

        // 履歴に追加（最大 MAX_AUDIT_HISTORY 件保持）
        self.history.push(report.clone());
        if self.history.len() > MAX_AUDIT_HISTORY {
            self.history.remove(0);
        }

        // 期間リセット
        self.last_audit_day = current_day;
        self.quests_completed_this_period = 0;

        report
    }

    /// 直近の監査履歴を新しい順で取得
    pub fn recent_history(&self) -> impl Iterator<Item = &AuditReport> {
        self.history.iter().rev()
    }

    /// ゲームオーバー判定（連続未達が上限に達したか）
    pub const fn is_game_over(&self) -> bool {
        self.consecutive_failures >= MAX_CONSECUTIVE_FAILURES
    }

    /// 次回監査までの残り日数
    pub const fn days_until_next_audit(&self, current_day: u32) -> u32 {
        let next_audit_day = self.last_audit_day + AUDIT_PERIOD_DAYS;
        next_audit_day.saturating_sub(current_day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_history_records_pass_warning_fail_and_caps_at_max() {
        let mut audit = MonthlyAudit::new();

        // 1回目: 合格（30日目）
        audit.record_quest_completion();
        let r1 = audit.execute_audit(30, GuildRank::F, 500);
        assert_eq!(r1.result, AuditResult::Pass);

        // 2回目: 警告（60日目、Dランク要件3件中1件のみ、資金は十分）
        audit.record_quest_completion();
        let r2 = audit.execute_audit(60, GuildRank::D, 1000);
        assert_eq!(r2.result, AuditResult::Warning);
        assert_eq!(r2.tribute_paid, 400);
        assert_eq!(r2.tribute_required, 400);
        assert_eq!(r2.quests_completed, 1);
        assert_eq!(r2.quests_required, 3);

        // 3回目〜6回目: 未達（資金不足）
        for i in 3..=6 {
            let day = i * 30;
            let r = audit.execute_audit(day, GuildRank::F, 40);
            assert_eq!(r.result, AuditResult::Fail);
            assert_eq!(r.tribute_paid, 40);
            assert_eq!(r.tribute_required, 100);
        }

        // 履歴は最大 MAX_AUDIT_HISTORY (5) 件で古いものから押し出される
        assert_eq!(audit.history.len(), MAX_AUDIT_HISTORY);
        let recent_days: Vec<u32> = audit.recent_history().map(|r| r.audit_day).collect();
        assert_eq!(recent_days, vec![180, 150, 120, 90, 60]);
    }
}
