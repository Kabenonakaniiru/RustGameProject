use crate::core::GameState;
use crate::core::audit::{AUDIT_PERIOD_DAYS, AuditResult, MAX_CONSECUTIVE_FAILURES, MonthlyAudit};
use crate::core::guild_rank::PromotionRequirement;
use eframe::egui;

pub fn render_result(ui: &mut egui::Ui, state: &GameState) -> bool {
    if !state.game_over && !state.game_cleared {
        return false;
    }
    ui.vertical_centered(|ui| {
        ui.add_space(30.0);
        if state.game_cleared {
            ui.heading("🏆 ギルド・ストーリークリア");
        } else {
            ui.heading("💀 ギルド経営終了");
        }
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.label(format!("ギルド名称: {}", state.guild_name));
            ui.label(format!("ギルドマスター: {}", state.master_name));
            ui.label(format!("経過日数: {} 日", state.day));
            ui.label(format!("達成クエスト: {} 件", state.total_quests_completed));
            ui.label(format!("最終ランク: {}", state.guild_rank.display_name()));
            ui.label(format!(
                "総収入: {} G",
                state.total_commission + state.total_sales_revenue
            ));
            ui.label(format!("総支出: {} G", state.total_expenses));
            ui.label(format!("手元資金: {} G", state.gold));
            ui.label(format!("殿堂記録: {} 名", state.hall_of_fame.len()));
        });
    });
    ui.vertical_centered(|ui| ui.button("🏠 タイトルへ戻る").clicked())
        .inner
}

pub fn render(ui: &mut egui::Ui, state: &mut GameState) {
    ui.heading("🏛 ギルド基本情報・執務室");
    ui.separator();

    ui.group(|ui| {
        ui.heading("🧭 次にやること");
        let (tab_name, guidance) = first_action_guidance(state);
        ui.strong(format!("まずは「{tab_name}」へ"));
        ui.label(guidance);
    });
    ui.add_space(12.0);

    let available_width = ui.available_width();
    let is_wide = available_width >= 700.0;

    // ギルド基本情報 ＆ 発注勢力信頼度
    if is_wide {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                render_basic_info(ui, state);
            });

            ui.add_space(30.0);

            ui.group(|ui| {
                render_faction_trust(ui, state);
            });
        });
    } else {
        ui.vertical(|ui| {
            render_basic_info(ui, state);
            ui.add_space(8.0);
            ui.group(|ui| {
                render_faction_trust(ui, state);
            });
        });
    }

    ui.add_space(12.0);

    // 月次監査情報 ＆ 昇格要件
    if is_wide {
        ui.horizontal(|ui| {
            ui.group(|ui| {
                render_audit_info(ui, state);
            });

            ui.add_space(15.0);

            ui.group(|ui| {
                render_promotion_info(ui, state);
            });
        });
    } else {
        ui.vertical(|ui| {
            ui.group(|ui| {
                render_audit_info(ui, state);
            });

            ui.add_space(8.0);

            ui.group(|ui| {
                render_promotion_info(ui, state);
            });
        });
    }

    ui.add_space(12.0);
    ui.group(|ui| {
        ui.heading("💰 財務ハイライト");
        ui.label(format!("現在の手元資金: {} G", state.gold));
        let daily_expense = state.daily_total_expenses();
        ui.label(format!(
            "次回監査予定上納金: {} G",
            state.guild_rank.monthly_tribute()
        ));
        ui.label(format!("日次固定支出: {daily_expense} G/日"));
        if daily_expense > 0 {
            let runway = state.gold / daily_expense;
            ui.colored_label(
                if runway >= 30 {
                    egui::Color32::from_rgb(100, 220, 100)
                } else if runway >= 7 {
                    egui::Color32::from_rgb(255, 190, 80)
                } else {
                    egui::Color32::from_rgb(255, 100, 100)
                },
                format!("固定経費の資金余力: 約 {runway} 日分"),
            );
        } else {
            ui.label("固定経費は現在発生していません。");
        }
        ui.label(format!("累計素材売却益: +{} G", state.total_sales_revenue));
        ui.label(format!("累計仲介手数料: +{} G", state.total_commission));
        ui.label(format!("累計固定支出費: -{} G", state.total_expenses));

        let net_balance = state.total_sales_revenue + state.total_commission - state.total_expenses;
        let color = if net_balance >= 0 {
            egui::Color32::from_rgb(100, 220, 100)
        } else {
            egui::Color32::from_rgb(255, 100, 100)
        };
        ui.colored_label(color, format!("通算純収益: {net_balance} G"));
    });
}

fn render_basic_info(ui: &mut egui::Ui, state: &GameState) {
    ui.label(format!("ギルド名称: {}", state.guild_name));
    ui.label(format!("ギルドマスター: {}", state.master_name));
    ui.label(format!("開業拠点: {}", state.location));
    ui.label(format!("ギルドランク: {}", state.guild_rank.display_name()));
    ui.label(format!("ギルド名声: {} pt", state.reputation));
    ui.label(format!(
        "累計クエスト達成: {} 件",
        state.total_quests_completed
    ));
    ui.label(format!(
        "所属冒険者数: {} 名 (編成部隊: {}隊)",
        state.adventurers.len(),
        state.parties.len()
    ));
    ui.label(format!(
        "雇用職員・教官数: {} 名",
        state.staff_list.len() + state.training_dojo.instructors.len()
    ));
    ui.label(format!(
        "ギルド殿堂・追悼録: {} 名",
        state.hall_of_fame.len()
    ));
}

fn render_faction_trust(ui: &mut egui::Ui, state: &GameState) {
    ui.heading("🤝 発注勢力との信頼度");
    for (faction, trust) in &state.faction_trust {
        let color = if *trust >= 20 {
            egui::Color32::from_rgb(100, 220, 100)
        } else if *trust >= 0 {
            egui::Color32::from_rgb(200, 200, 100)
        } else {
            egui::Color32::from_rgb(255, 100, 100)
        };
        ui.colored_label(color, format!("{}: {} pt", faction.name(), trust));
    }
}

const fn first_action_guidance(state: &GameState) -> (&'static str, &'static str) {
    if !state.pending_recruits.is_empty() {
        return (
            "⚔ 冒険者管理",
            "志願者が待機しています。候補を確認して採用し、ギルドの活動を始めましょう。",
        );
    }
    if state.parties.is_empty() {
        return (
            "📋 受付・クエスト派遣",
            "部隊を作成し、所属冒険者を配属してからクエストへ派遣します。",
        );
    }
    if state.quests.is_empty() {
        return (
            "📋 受付・クエスト派遣",
            "依頼ボードを確認して、部隊に合ったクエストを選びます。",
        );
    }
    (
        "📋 受付・クエスト派遣",
        "クエストを確認し、推奨戦力を目安に部隊を派遣します。",
    )
}

fn render_audit_info(ui: &mut egui::Ui, state: &GameState) {
    ui.heading("⚖️ 冒険者連盟 月次監査");
    let days_left = state.audit.days_until_next_audit(state.day);
    ui.label(format!(
        "次回監査まで: 残り {days_left} 日 ({AUDIT_PERIOD_DAYS} 日周期)"
    ));
    ui.label(format!(
        "今期の依頼達成: {} / {} 件",
        state.audit.quests_completed_this_period,
        state.guild_rank.monthly_quest_requirement()
    ));
    ui.label(format!(
        "予定納付上納金: {} G",
        state.guild_rank.monthly_tribute()
    ));

    if state.audit.consecutive_failures > 0 {
        ui.colored_label(
            egui::Color32::from_rgb(255, 100, 100),
            format!(
                "⚠️ 連続未達回数: {} / {}（{}回で認可取消）",
                state.audit.consecutive_failures,
                MAX_CONSECUTIVE_FAILURES,
                MAX_CONSECUTIVE_FAILURES,
            ),
        );
    } else {
        ui.colored_label(
            egui::Color32::from_rgb(100, 220, 100),
            "連盟認可ステータス: 良好 (問題なし)",
        );
    }

    ui.add_space(6.0);
    render_audit_history(ui, &state.audit);
}

const fn audit_result_badge(result: AuditResult) -> (egui::Color32, &'static str) {
    match result {
        AuditResult::Pass => (egui::Color32::from_rgb(100, 220, 100), "✅"),
        AuditResult::Warning => (egui::Color32::from_rgb(255, 190, 80), "⚠️"),
        AuditResult::Fail => (egui::Color32::from_rgb(255, 100, 100), "❌"),
    }
}

fn render_audit_history(ui: &mut egui::Ui, audit: &MonthlyAudit) {
    ui.collapsing(
        format!("📜 直近の監査履歴 ({}件)", audit.history.len()),
        |ui| {
            if audit.history.is_empty() {
                ui.colored_label(
                    egui::Color32::GRAY,
                    format!("まだ監査履歴はありません（初回監査は{AUDIT_PERIOD_DAYS}日目）。"),
                );
                return;
            }

            egui::Grid::new("audit_history_grid")
                .striped(true)
                .spacing([12.0, 4.0])
                .show(ui, |ui| {
                    ui.strong("監査日");
                    ui.strong("判定");
                    ui.strong("納付額");
                    ui.strong("達成件数");
                    ui.end_row();

                    for report in audit.recent_history() {
                        ui.label(format!("{}日目", report.audit_day));

                        let (color, icon) = audit_result_badge(report.result);
                        ui.colored_label(color, format!("{icon} {}", report.result.display_name()))
                            .on_hover_text(&report.message);

                        ui.label(format!(
                            "{} / {} G",
                            report.tribute_paid, report.tribute_required
                        ));
                        ui.label(format!(
                            "{} / {} 件",
                            report.quests_completed, report.quests_required
                        ));
                        ui.end_row();
                    }
                });
        },
    );
}

const fn requirement_color(met: bool) -> egui::Color32 {
    if met {
        egui::Color32::from_rgb(100, 220, 100)
    } else {
        egui::Color32::from_rgb(220, 180, 100)
    }
}

fn render_promotion_info(ui: &mut egui::Ui, state: &GameState) {
    ui.heading("🎖️ ギルドランク昇格状況");
    if let Some(next) = state.guild_rank.next_rank() {
        ui.label(format!("目標ランク: {}", next.display_name()));
        if let Some(req) = PromotionRequirement::for_rank(next) {
            ui.colored_label(
                requirement_color(state.reputation >= req.required_reputation),
                format!(
                    "・総合名声: {} / {} pt",
                    state.reputation, req.required_reputation
                ),
            );

            ui.colored_label(
                requirement_color(state.total_quests_completed >= req.required_total_quests),
                format!(
                    "・累計クエスト達成: {} / {} 件",
                    state.total_quests_completed, req.required_total_quests
                ),
            );

            ui.colored_label(
                requirement_color(state.day >= req.required_min_days),
                format!(
                    "・運営実績日数: {} / {} 日",
                    state.day, req.required_min_days
                ),
            );

            for status in req.faction_trust_statuses(&state.faction_trust) {
                ui.colored_label(
                    requirement_color(status.is_met),
                    format!("・{}", status.summary_text),
                );
            }
        }
    } else {
        ui.colored_label(
            egui::Color32::from_rgb(255, 215, 0),
            "🏆 最高峰の Sランク（伝説級）ギルドです！",
        );
    }
}
