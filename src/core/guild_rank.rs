use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use super::quest::ClientFaction;

/// ギルドランク（F → E → D → C → B → A → S の7段階）
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[derive(Default)]
pub enum GuildRank {
    #[default]
    F,
    E,
    D,
    C,
    B,
    A,
    S,
}

impl GuildRank {
    /// 表示名
    pub const fn display_name(&self) -> &'static str {
        match self {
            Self::F => "F（見習い）",
            Self::E => "E（銅級）",
            Self::D => "D（鉄級）",
            Self::C => "C（銀級）",
            Self::B => "B（金級）",
            Self::A => "A（白金級）",
            Self::S => "S（伝説級）",
        }
    }

    /// ランク記号（短縮表示）
    pub const fn symbol(&self) -> &'static str {
        match self {
            Self::F => "F",
            Self::E => "E",
            Self::D => "D",
            Self::C => "C",
            Self::B => "B",
            Self::A => "A",
            Self::S => "S",
        }
    }

    /// 次のランク（Sランクの場合はNone）
    pub const fn next_rank(&self) -> Option<Self> {
        match self {
            Self::F => Some(Self::E),
            Self::E => Some(Self::D),
            Self::D => Some(Self::C),
            Self::C => Some(Self::B),
            Self::B => Some(Self::A),
            Self::A => Some(Self::S),
            Self::S => None,
        }
    }

    /// 月次監査の上納金額
    pub const fn monthly_tribute(&self) -> i64 {
        match self {
            Self::F => 100,
            Self::E => 200,
            Self::D => 400,
            Self::C => 800,
            Self::B => 1500,
            Self::A => 3000,
            Self::S => 5000,
        }
    }

    /// 月次監査の最低クエスト完了要件
    pub const fn monthly_quest_requirement(&self) -> u32 {
        match self {
            Self::F => 1,
            Self::E => 2,
            Self::D => 3,
            Self::C => 4,
            Self::B => 5,
            Self::A => 6,
            Self::S => 8,
        }
    }
}

impl std::fmt::Display for GuildRank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}


/// 昇格に必要な条件
#[derive(Debug, Clone)]
pub struct PromotionRequirement {
    /// 対象ランク（このランクへの昇格条件）
    pub target_rank: GuildRank,
    /// 必要な総合名声値
    pub required_reputation: u32,
    /// 必要な最低勢力信頼度（指定勢力それぞれの最低ライン）
    pub min_faction_trust: Vec<(FactionTrustRequirement, i32)>,
    /// 必要なクエスト完了総数（ギルド全体の累計）
    pub required_total_quests: u32,
    /// 必要最低経過日数
    pub required_min_days: u32,
}

/// 勢力信頼度の要求条件タイプ
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactionTrustRequirement {
    /// いずれか1つの勢力が条件を満たす
    Any,
    /// すべての勢力が条件を満たす
    All,
    /// 特定の勢力が条件を満たす
    Specific(ClientFaction),
}

/// 勢力信頼度条件の達成状況サマリー
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactionTrustStatus {
    /// 項目名（`progress_summary` 等で使用）
    pub label: String,
    /// 現在の代表値（Any=最高値、All=最低値、Specific=対象勢力の値）
    pub current: i32,
    /// 目標信頼度
    pub required: i32,
    /// 条件を満たしているか
    pub is_met: bool,
    /// UI表示用の詳細テキスト
    pub summary_text: String,
}

impl FactionTrustRequirement {
    /// 勢力信頼度マップに対する達成状況と表示用サマリーを算出
    pub fn evaluate(
        &self,
        faction_trust: &HashMap<ClientFaction, i32>,
        required: i32,
    ) -> FactionTrustStatus {
        match self {
            Self::Any => {
                let current = faction_trust.values().copied().max().unwrap_or(0);
                let is_met = faction_trust.values().any(|&t| t >= required);
                let label = "勢力信頼度（いずれか1勢力）".to_string();
                let summary_text = format!("{label}: 最大 {current} / {required} pt");
                FactionTrustStatus {
                    label,
                    current,
                    required,
                    is_met,
                    summary_text,
                }
            }
            Self::All => {
                let values: Vec<i32> = ClientFaction::ALL
                    .iter()
                    .map(|f| faction_trust.get(f).copied().unwrap_or(0))
                    .collect();
                let current = values.iter().copied().min().unwrap_or(0);
                let met_count = values.iter().filter(|&&t| t >= required).count();
                let total_factions = ClientFaction::ALL.len();
                let is_met = met_count == total_factions;
                let label = "勢力信頼度（全勢力）".to_string();
                let summary_text = format!(
                    "{label}: 最低 {current} / {required} pt（{met_count}/{total_factions}勢力達成）"
                );
                FactionTrustStatus {
                    label,
                    current,
                    required,
                    is_met,
                    summary_text,
                }
            }
            Self::Specific(faction) => {
                let current = faction_trust.get(faction).copied().unwrap_or(0);
                let is_met = current >= required;
                let label = format!("勢力信頼度（{}）", faction.name());
                let summary_text = format!("{label}: {current} / {required} pt");
                FactionTrustStatus {
                    label,
                    current,
                    required,
                    is_met,
                    summary_text,
                }
            }
        }
    }
}

impl PromotionRequirement {
    /// 各ランクの昇格条件を取得
    pub fn for_rank(target: GuildRank) -> Option<Self> {
        match target {
            GuildRank::F => None, // Fランクは初期ランク、昇格先はない
            GuildRank::E => Some(Self {
                target_rank: GuildRank::E,
                required_reputation: 50,
                min_faction_trust: vec![(FactionTrustRequirement::Any, 15)],
                required_total_quests: 5,
                required_min_days: 15,
            }),
            GuildRank::D => Some(Self {
                target_rank: GuildRank::D,
                required_reputation: 120,
                min_faction_trust: vec![(FactionTrustRequirement::Any, 25)],
                required_total_quests: 15,
                required_min_days: 45,
            }),
            GuildRank::C => Some(Self {
                target_rank: GuildRank::C,
                required_reputation: 250,
                min_faction_trust: vec![(FactionTrustRequirement::Any, 40)],
                required_total_quests: 30,
                required_min_days: 90,
            }),
            GuildRank::B => Some(Self {
                target_rank: GuildRank::B,
                required_reputation: 500,
                min_faction_trust: vec![
                    // いずれか2勢力が50以上 → Any(50) を2回チェックする代わりに、
                    // ここでは簡易的に「いずれか1勢力が50以上」とする
                    (FactionTrustRequirement::Any, 50),
                ],
                required_total_quests: 60,
                required_min_days: 180,
            }),
            GuildRank::A => Some(Self {
                target_rank: GuildRank::A,
                required_reputation: 1000,
                min_faction_trust: vec![(FactionTrustRequirement::All, 60)],
                required_total_quests: 120,
                required_min_days: 365,
            }),
            GuildRank::S => Some(Self {
                target_rank: GuildRank::S,
                required_reputation: 2000,
                min_faction_trust: vec![(FactionTrustRequirement::All, 80)],
                required_total_quests: 250,
                required_min_days: 730,
            }),
        }
    }

    /// 勢力信頼度条件の達成状況一覧を取得
    pub fn faction_trust_statuses(
        &self,
        faction_trust: &HashMap<ClientFaction, i32>,
    ) -> Vec<FactionTrustStatus> {
        self.min_faction_trust
            .iter()
            .map(|(req_type, min_trust)| req_type.evaluate(faction_trust, *min_trust))
            .collect()
    }

    /// 条件を満たしているかチェック
    pub fn is_met(
        &self,
        reputation: u32,
        faction_trust: &HashMap<ClientFaction, i32>,
        total_quests: u32,
        current_day: u32,
    ) -> bool {
        // 名声チェック
        if reputation < self.required_reputation {
            return false;
        }

        // クエスト完了数チェック
        if total_quests < self.required_total_quests {
            return false;
        }

        // 経過日数チェック
        if current_day < self.required_min_days {
            return false;
        }

        // 勢力信頼度チェック
        self.faction_trust_statuses(faction_trust)
            .iter()
            .all(|status| status.is_met)
    }

    /// 達成度をパーセンテージで表示するための進捗情報
    pub fn progress_summary(
        &self,
        reputation: u32,
        faction_trust: &HashMap<ClientFaction, i32>,
        total_quests: u32,
        current_day: u32,
    ) -> Vec<(String, u32, u32)> {
        let mut items = vec![
            (
                "総合名声".to_string(),
                reputation.min(self.required_reputation),
                self.required_reputation,
            ),
            (
                "クエスト完了数".to_string(),
                total_quests.min(self.required_total_quests),
                self.required_total_quests,
            ),
            (
                "経過日数".to_string(),
                current_day.min(self.required_min_days),
                self.required_min_days,
            ),
        ];

        for status in self.faction_trust_statuses(faction_trust) {
            let target = status.required.max(0) as u32;
            let current = status.current.max(0) as u32;
            items.push((status.label, current.min(target), target));
        }

        items
    }
}
