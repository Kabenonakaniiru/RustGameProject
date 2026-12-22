use super::*;

#[test]
fn test_monthly_audit_pass_and_game_over() {
    let mut state = GameState::new_default();
    state.gold = 10000; // 30日間の固定費（145G/日）を支払える十分な資金
    // Fランク: 月次上納金 100G, クエスト完了要件 1件
    assert_eq!(state.guild_rank, GuildRank::F);
    assert_eq!(state.guild_rank.monthly_tribute(), 100);
    assert_eq!(state.guild_rank.monthly_quest_requirement(), 1);

    // 1件クエストを完了させる（記録）
    state.audit.record_quest_completion();

    // 30日進める
    for _ in 0..29 {
        state.advance_day();
    }
    assert_eq!(state.day, 30);
    assert_eq!(state.audit.consecutive_failures, 0);
    // 30日目の監査で上納金100Gが引き落とされている（日次経費引き落としも加味）
    assert_eq!(state.audit.last_audit_day, 30);
    assert_eq!(state.audit.history.len(), 1);
    assert_eq!(state.audit.history[0].result, AuditResult::Pass);

    // 今度はクエスト完了数0件、資金も0Gにして3回連続未達にさせる
    state.gold = 0;
    // 60日目（1回目未達）
    for _ in 0..30 {
        state.advance_day();
    }
    assert_eq!(state.audit.consecutive_failures, 1);
    assert!(!state.game_over);

    // 90日目（2回目未達）
    for _ in 0..30 {
        state.advance_day();
    }
    assert_eq!(state.audit.consecutive_failures, 2);
    assert!(!state.game_over);

    // 120日目（3回目未達 → ゲームオーバー）
    for _ in 0..30 {
        state.advance_day();
    }
    assert_eq!(state.audit.consecutive_failures, 3);
    assert!(state.game_over);
}

#[test]
fn test_guild_rank_promotion() {
    let mut state = GameState::new_default();
    assert_eq!(state.guild_rank, GuildRank::F);

    // Eランク昇格条件: 名声50, クエスト累計5件, 経過日数15日, 信頼度いずれか15以上
    state.reputation = 60;
    state.total_quests_completed = 6;
    state.faction_trust.insert(ClientFaction::Kingdom, 20);

    // まだ15日未満なので昇格しない
    state.check_promotion();
    assert_eq!(state.guild_rank, GuildRank::F);

    // 15日目まで進める
    for _ in 0..14 {
        state.advance_day();
    }
    // 15日目の advance_day で昇格チェックが自動発火
    assert_eq!(state.guild_rank, GuildRank::E);
}

#[test]
fn test_ledger_breakdown_separates_tribute_and_matches_monthly_summaries() {
    use finance::{LedgerEntry, LedgerKind, build_ledger_breakdown, build_monthly_summaries};

    let entries = vec![
        LedgerEntry::new(2, LedgerKind::DailyExpense, 100),
        LedgerEntry::new(5, LedgerKind::Commission, 300),
        LedgerEntry::new(10, LedgerKind::SalesRevenue, 150),
        LedgerEntry::new(30, LedgerKind::Tribute, 200),
        LedgerEntry::new(31, LedgerKind::DailyExpense, 120),
        LedgerEntry::new(45, LedgerKind::Commission, 250),
        LedgerEntry::new(60, LedgerKind::Tribute, 220),
    ];

    let breakdown = build_ledger_breakdown(&entries, 0, 0, 0);
    assert_eq!(breakdown.commission, 550);
    assert_eq!(breakdown.sales_revenue, 150);
    assert_eq!(breakdown.daily_expense, 220);
    assert_eq!(breakdown.tribute, 420);
    assert_eq!(breakdown.total_income(), 700);
    assert_eq!(breakdown.total_expense(), 640);
    assert_eq!(breakdown.net(), 60);

    // 月次サマリー合計と完全一致すること
    let monthly = build_monthly_summaries(&entries);
    assert_eq!(
        monthly.iter().map(|s| s.commission).sum::<i64>(),
        breakdown.commission
    );
    assert_eq!(
        monthly.iter().map(|s| s.sales_revenue).sum::<i64>(),
        breakdown.sales_revenue
    );
    assert_eq!(
        monthly.iter().map(|s| s.daily_expense).sum::<i64>(),
        breakdown.daily_expense
    );
    assert_eq!(
        monthly.iter().map(|s| s.tribute).sum::<i64>(),
        breakdown.tribute
    );
    assert_eq!(
        monthly
            .iter()
            .map(finance::MonthlySummary::total_expense)
            .sum::<i64>(),
        breakdown.total_expense()
    );
}

#[test]
fn test_ledger_breakdown_empty_ledger_fallback() {
    use finance::build_ledger_breakdown;

    let breakdown = build_ledger_breakdown(&[], 400, 250, 900);
    assert_eq!(breakdown.commission, 400);
    assert_eq!(breakdown.sales_revenue, 250);
    assert_eq!(breakdown.daily_expense, 900);
    assert_eq!(breakdown.tribute, 0);
    assert_eq!(breakdown.total_income(), 650);
    assert_eq!(breakdown.total_expense(), 900);
    assert_eq!(breakdown.net(), -250);
}

#[test]
fn test_game_state_ledger_breakdown_with_monthly_audit() {
    use finance::build_monthly_summaries;

    let mut state = GameState::new_default();
    state.gold = 5000;
    state.sell_item(0);
    state
        .dispatch_quest_party(0, 1)
        .expect("Dispatch should succeed");

    // 30日目の月次監査（上納金発生）まで進める
    for _ in 0..29 {
        state.advance_day();
    }
    assert_eq!(state.day, 30);

    let breakdown = state.ledger_breakdown();
    assert!(breakdown.daily_expense > 0);
    assert!(breakdown.tribute > 0);
    assert_eq!(breakdown.total_expense(), state.total_expenses);
    assert_eq!(breakdown.commission, state.total_commission);
    assert_eq!(breakdown.sales_revenue, state.total_sales_revenue);
    // 固定経費と上納金が分離されていること
    assert!(breakdown.daily_expense < state.total_expenses);

    let monthly = build_monthly_summaries(&state.ledger);
    assert_eq!(monthly.len(), 1);
    assert_eq!(monthly[0].daily_expense, breakdown.daily_expense);
    assert_eq!(monthly[0].tribute, breakdown.tribute);
    assert_eq!(monthly[0].commission, breakdown.commission);
    assert_eq!(monthly[0].sales_revenue, breakdown.sales_revenue);
}

#[test]
fn test_faction_trust_requirement_any() {
    use std::collections::HashMap;

    // 空マップは未達（0扱い）
    let empty = HashMap::new();
    let empty_status = FactionTrustRequirement::Any.evaluate(&empty, 15);
    assert!(!empty_status.is_met);
    assert_eq!(empty_status.current, 0);
    assert_eq!(empty_status.required, 15);

    // 負値のみの場合は最大値を維持して未達
    let mut negative = HashMap::new();
    negative.insert(ClientFaction::Kingdom, -10);
    negative.insert(ClientFaction::Commerce, -4);
    let neg_status = FactionTrustRequirement::Any.evaluate(&negative, 15);
    assert!(!neg_status.is_met);
    assert_eq!(neg_status.current, -4);

    // いずれか1勢力が基準以上なら達成
    let mut met = HashMap::new();
    met.insert(ClientFaction::Kingdom, 10);
    met.insert(ClientFaction::Commerce, 22);
    met.insert(ClientFaction::Civilian, 5);
    let met_status = FactionTrustRequirement::Any.evaluate(&met, 15);
    assert!(met_status.is_met);
    assert_eq!(met_status.current, 22);
    assert_eq!(met_status.label, "勢力信頼度（いずれか1勢力）");
    assert!(met_status.summary_text.contains("最大 22 / 15 pt"));
}

#[test]
fn test_faction_trust_requirement_all() {
    use std::collections::HashMap;

    // 2/3勢力のみ基準以上 → 未達（最小値を報告）
    let mut partial = HashMap::new();
    partial.insert(ClientFaction::Kingdom, 70);
    partial.insert(ClientFaction::Commerce, 65);
    partial.insert(ClientFaction::Civilian, 45);
    let partial_status = FactionTrustRequirement::All.evaluate(&partial, 60);
    assert!(!partial_status.is_met);
    assert_eq!(partial_status.current, 45);
    assert_eq!(partial_status.required, 60);
    assert_eq!(partial_status.label, "勢力信頼度（全勢力）");
    assert!(partial_status.summary_text.contains("最低 45 / 60 pt"));
    assert!(partial_status.summary_text.contains("2/3勢力達成"));

    // 全勢力が基準以上 → 達成
    partial.insert(ClientFaction::Civilian, 60);
    let met_status = FactionTrustRequirement::All.evaluate(&partial, 60);
    assert!(met_status.is_met);
    assert_eq!(met_status.current, 60);
    assert!(met_status.summary_text.contains("3/3勢力達成"));

    // 未登録勢力がある場合は0扱いとなり未達
    let mut missing = HashMap::new();
    missing.insert(ClientFaction::Kingdom, 80);
    missing.insert(ClientFaction::Commerce, 80);
    let missing_status = FactionTrustRequirement::All.evaluate(&missing, 60);
    assert!(!missing_status.is_met);
    assert_eq!(missing_status.current, 0);
    assert!(missing_status.summary_text.contains("2/3勢力達成"));
}

#[test]
fn test_faction_trust_requirement_specific() {
    use std::collections::HashMap;

    let mut trust = HashMap::new();
    trust.insert(ClientFaction::Kingdom, 12);
    trust.insert(ClientFaction::Commerce, 50);

    let req = FactionTrustRequirement::Specific(ClientFaction::Kingdom);
    let unmet = req.evaluate(&trust, 25);
    assert!(!unmet.is_met);
    assert_eq!(unmet.current, 12);
    assert_eq!(unmet.required, 25);
    assert!(unmet.label.contains(ClientFaction::Kingdom.name()));
    assert!(unmet.summary_text.contains("12 / 25 pt"));

    trust.insert(ClientFaction::Kingdom, 25);
    let met = req.evaluate(&trust, 25);
    assert!(met.is_met);
    assert_eq!(met.current, 25);
    assert!(met.summary_text.contains("25 / 25 pt"));
}

#[test]
fn test_promotion_progress_summary_and_is_met_consistency() {
    use std::collections::HashMap;

    let req_e = PromotionRequirement::for_rank(GuildRank::E).unwrap();
    let mut trust = HashMap::new();
    trust.insert(ClientFaction::Kingdom, -5);
    trust.insert(ClientFaction::Commerce, 10);
    trust.insert(ClientFaction::Civilian, 20);

    let statuses = req_e.faction_trust_statuses(&trust);
    assert_eq!(statuses.len(), 1);
    assert!(statuses[0].is_met);
    assert!(req_e.is_met(50, &trust, 5, 15));

    let summary = req_e.progress_summary(80, &trust, 3, 10);
    assert_eq!(summary.len(), 4);
    assert_eq!(summary[0], ("総合名声".to_string(), 50, 50));
    assert_eq!(summary[1], ("クエスト完了数".to_string(), 3, 5));
    assert_eq!(summary[2], ("経過日数".to_string(), 10, 15));
    assert_eq!(
        summary[3],
        ("勢力信頼度（いずれか1勢力）".to_string(), 15, 15)
    );

    // 信頼度が負値の場合、progress_summary 上は 0 にクランプされ is_met は false
    let mut neg_trust = HashMap::new();
    neg_trust.insert(ClientFaction::Kingdom, -5);
    assert!(!req_e.is_met(100, &neg_trust, 10, 30));
    let neg_summary = req_e.progress_summary(100, &neg_trust, 10, 30);
    assert_eq!(
        neg_summary[3],
        ("勢力信頼度（いずれか1勢力）".to_string(), 0, 15)
    );

    // All 条件 (Aランク) の進捗サマリー
    let req_a = PromotionRequirement::for_rank(GuildRank::A).unwrap();
    let mut a_trust = HashMap::new();
    a_trust.insert(ClientFaction::Kingdom, 70);
    a_trust.insert(ClientFaction::Commerce, 40);
    a_trust.insert(ClientFaction::Civilian, 65);
    assert!(!req_a.is_met(1200, &a_trust, 150, 400));
    let a_summary = req_a.progress_summary(1200, &a_trust, 150, 400);
    assert_eq!(a_summary[3], ("勢力信頼度（全勢力）".to_string(), 40, 60));

    // Specific 条件を含むカスタム要件
    let custom_req = PromotionRequirement {
        target_rank: GuildRank::C,
        required_reputation: 100,
        min_faction_trust: vec![(
            FactionTrustRequirement::Specific(ClientFaction::Commerce),
            30,
        )],
        required_total_quests: 10,
        required_min_days: 30,
    };
    assert!(custom_req.is_met(100, &a_trust, 10, 30));
    let custom_summary = custom_req.progress_summary(100, &a_trust, 10, 30);
    assert_eq!(
        custom_summary[3],
        (
            format!("勢力信頼度（{}）", ClientFaction::Commerce.name()),
            30,
            30
        )
    );
}
