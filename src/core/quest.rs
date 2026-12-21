use super::adventurer::{Adventurer, SkillType};
use super::guild_rank::GuildRank;
use super::inventory::InventoryItem;
use super::party::Party;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// クライアント（発注者）勢力
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ClientFaction {
    Kingdom,  // 王国・公的機関（治安維持・大型討伐、名声獲得大）
    Commerce, // 商業ギルド・商家（採取護衛・調達、報酬金大）
    Civilian, // 民間・地域住民（害獣駆除・採取、若手育成・基礎信頼）
}

impl ClientFaction {
    /// 全発注勢力の一覧（表示・判定順）
    pub const ALL: [Self; 3] = [Self::Kingdom, Self::Commerce, Self::Civilian];

    pub const fn name(&self) -> &'static str {
        match self {
            Self::Kingdom => "王宮・騎士団",
            Self::Commerce => "商業連盟・商家",
            Self::Civilian => "地域・民間自治会",
        }
    }
}

/// クエスト難易度
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum QuestDifficulty {
    F,
    E,
    D,
    C,
    B,
    A,
    S,
}

impl QuestDifficulty {
    pub const fn name(&self) -> &'static str {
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

    /// 要求総合戦闘力・能力スコアの目安
    pub const fn base_target_score(&self) -> u32 {
        match self {
            Self::F => 25,
            Self::E => 50,
            Self::D => 100,
            Self::C => 180,
            Self::B => 300,
            Self::A => 500,
            Self::S => 800,
        }
    }
}

impl std::fmt::Display for QuestDifficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// クエスト結果の詳細
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuestResolution {
    pub outcome: QuestOutcomeType,
    pub guild_commission: i64,
    pub loot_items: Vec<InventoryItem>,
    pub fame_gain: u32,
    pub trust_change: i32,
    pub injured_member_ids: Vec<(u64, u32)>, // (冒険者ID, 療養所要日数)
    pub fallen_member_ids: Vec<u64>,         // 戦死した冒険者ID
    pub log_summary: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum QuestOutcomeType {
    GreatSuccess,
    Success,
    Failure,
    Catastrophe,
}

impl QuestOutcomeType {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::GreatSuccess => "大成功",
            Self::Success => "成功",
            Self::Failure => "失敗",
            Self::Catastrophe => "壊滅（大失敗）",
        }
    }
}

/// クエスト完了結果レポート（UI表示・プレイヤー通知用）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuestReport {
    pub quest_title: String,
    pub party_name: String,
    pub outcome: QuestOutcomeType,
    pub commission: i64,
    pub fame_gain: u32,
    pub trust_change: i32,
    pub loot_items: Vec<String>,
    pub injured_names: Vec<(String, u32)>,
    pub fallen_names: Vec<String>,
    pub log_summary: String,
    pub completed_day: u32,
}

/// 既存セーブ互換用のデフォルト掲示期限（日数）
pub const DEFAULT_QUEST_EXPIRY_DAYS: u32 = 14;

const fn default_quest_expiry_days() -> u32 {
    DEFAULT_QUEST_EXPIRY_DAYS
}

/// 難易度に応じた初期掲示期限（日数）
pub const fn default_expiry_days_for_difficulty(difficulty: QuestDifficulty) -> u32 {
    match difficulty {
        QuestDifficulty::F | QuestDifficulty::E => 10,
        QuestDifficulty::D | QuestDifficulty::C => 14,
        QuestDifficulty::B | QuestDifficulty::A | QuestDifficulty::S => 21,
    }
}

/// クエスト定義
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Quest {
    pub id: u64,
    pub title: String,
    pub faction: ClientFaction,
    pub location: String,
    pub difficulty: QuestDifficulty,
    pub recommended_skill: SkillType, // 推奨スキル（適合すると大幅有利）
    pub reward_estimate: i64,
    pub days_required: u32,
    pub days_remaining: u32,
    #[serde(default = "default_quest_expiry_days")]
    pub days_until_expiry: u32,
    pub is_dispatched: bool,
    pub assigned_party_id: Option<u64>,
    pub assigned_party_name: Option<String>,
}

impl Quest {
    pub const fn battle_exp_amount(&self, outcome: QuestOutcomeType) -> u32 {
        let difficulty_base = match self.difficulty {
            QuestDifficulty::F => 10,
            QuestDifficulty::E => 15,
            QuestDifficulty::D => 20,
            QuestDifficulty::C => 30,
            QuestDifficulty::B => 45,
            QuestDifficulty::A => 60,
            QuestDifficulty::S => 80,
        };
        let outcome_multiplier = match outcome {
            QuestOutcomeType::GreatSuccess => 100,
            QuestOutcomeType::Success => 75,
            QuestOutcomeType::Failure => 50,
            QuestOutcomeType::Catastrophe => 30,
        };
        difficulty_base * outcome_multiplier / 100
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: u64,
        title: impl Into<String>,
        faction: ClientFaction,
        location: impl Into<String>,
        difficulty: QuestDifficulty,
        recommended_skill: SkillType,
        reward_estimate: i64,
        days_required: u32,
    ) -> Self {
        Self {
            id,
            title: title.into(),
            faction,
            location: location.into(),
            difficulty,
            recommended_skill,
            reward_estimate,
            days_required,
            days_remaining: 0,
            days_until_expiry: default_expiry_days_for_difficulty(difficulty),
            is_dispatched: false,
            assigned_party_id: None,
            assigned_party_name: None,
        }
    }

    /// クエストをパーティに派遣する
    pub fn dispatch(&mut self, party: &Party) {
        self.is_dispatched = true;
        self.days_remaining = self.days_required;
        self.assigned_party_id = Some(party.id);
        self.assigned_party_name = Some(party.name.clone());
    }

    /// ギルド仲介手数料基本額（15%）
    pub fn calculate_base_commission(&self) -> i64 {
        (self.reward_estimate as f64 * 0.15) as i64
    }

    /// クエスト成否を判定・解決する
    pub fn resolve<R: Rng>(
        &self,
        party: &mut Party,
        adventurers: &[Adventurer],
        rng: &mut R,
    ) -> QuestResolution {
        let members: Vec<&Adventurer> = party
            .member_ids
            .iter()
            .filter_map(|id| adventurers.iter().find(|a| a.id == *id))
            .collect();

        if members.is_empty() {
            return QuestResolution {
                outcome: QuestOutcomeType::Failure,
                guild_commission: 0,
                loot_items: Vec::new(),
                fame_gain: 0,
                trust_change: -2,
                injured_member_ids: Vec::new(),
                fallen_member_ids: Vec::new(),
                log_summary: format!("『{}』は参加メンバー不在で失敗となりました。", self.title),
            };
        }

        // 1. パーティの基礎戦闘力合計
        let base_power: u32 = members.iter().map(|m| m.total_combat_power()).sum();

        // 2. 推奨スキル適合ボーナス
        let skill_bonus: u32 = members
            .iter()
            .map(|m| m.skill_level(self.recommended_skill) * 20)
            .sum();

        // 3. 実効連携値（最大10人編成の統率状況を加味した倍率）
        let synergy = party.calculate_effective_synergy(adventurers);

        // 総実効スコア
        let party_score = ((base_power + skill_bonus) as f32 * synergy) as u32;

        // 乱数によるブレ（80%〜120%）
        let roll_percent = rng.gen_range(80..=120);
        let final_party_roll = (party_score * roll_percent) / 100;

        let target_score = self.difficulty.base_target_score();

        // 防御・治癒支援の充実度（戦死・負傷防止能力）
        let healing_power: u32 = members
            .iter()
            .map(|m| m.skill_level(SkillType::HealingMagic))
            .sum();
        let shield_power: u32 = members
            .iter()
            .map(|m| m.skill_level(SkillType::Shieldwork))
            .sum();

        if final_party_roll >= target_score * 3 / 2 {
            // 大成功（Targetの1.5倍以上）
            party.gain_cooperation(6.0);
            let commission = (self.calculate_base_commission() as f64 * 1.5) as i64;
            let fame = match self.faction {
                ClientFaction::Kingdom => 15,
                ClientFaction::Commerce => 8,
                ClientFaction::Civilian => 6,
            };
            let loot = self.generate_loot(QuestOutcomeType::GreatSuccess, rng);

            QuestResolution {
                outcome: QuestOutcomeType::GreatSuccess,
                guild_commission: commission,
                loot_items: loot,
                fame_gain: fame,
                trust_change: 4,
                injured_member_ids: Vec::new(),
                fallen_member_ids: Vec::new(),
                log_summary: format!(
                    "【大成功】部隊『{}』が『{}』で圧倒的な武功を挙げました！（手数料: {}G, 名声+{}）",
                    party.name, self.title, commission, fame
                ),
            }
        } else if final_party_roll >= target_score {
            // 通常成功
            party.gain_cooperation(3.0);
            let commission = self.calculate_base_commission();
            let fame = match self.faction {
                ClientFaction::Kingdom => 8,
                ClientFaction::Commerce => 4,
                ClientFaction::Civilian => 3,
            };
            let loot = self.generate_loot(QuestOutcomeType::Success, rng);

            QuestResolution {
                outcome: QuestOutcomeType::Success,
                guild_commission: commission,
                loot_items: loot,
                fame_gain: fame,
                trust_change: 2,
                injured_member_ids: Vec::new(),
                fallen_member_ids: Vec::new(),
                log_summary: format!(
                    "【成功】部隊『{}』が『{}』を無事完遂！（手数料: {}G, 名声+{}）",
                    party.name, self.title, commission, fame
                ),
            }
        } else if final_party_roll >= target_score / 2 {
            // 失敗（軽傷・療養）
            party.gain_cooperation(1.0); // 失敗でもわずかに経験
            let mut injured = Vec::new();
            // ランダムで1〜2名が負傷（療養 2〜5日）
            let injured_count = rng.gen_range(1..=2).min(members.len());
            for member in members.iter().take(injured_count) {
                // 治癒・盾術があれば療養日数が短縮
                let reduction = u32::midpoint(healing_power, shield_power);
                let days = (rng.gen_range(2..=5) - reduction as i32).max(1) as u32;
                injured.push((member.id, days));
            }

            QuestResolution {
                outcome: QuestOutcomeType::Failure,
                guild_commission: 0,
                loot_items: Vec::new(),
                fame_gain: 0,
                trust_change: -1,
                injured_member_ids: injured,
                fallen_member_ids: Vec::new(),
                log_summary: format!(
                    "【失敗】部隊『{}』は『{}』で苦戦し撤退しました（怪我人療養）。",
                    party.name, self.title
                ),
            }
        } else {
            // 壊滅的大失敗（戦死の危機）
            party.gain_cooperation(-4.0); // 混乱により連携値低下
            let mut injured = Vec::new();
            let mut fallen = Vec::new();

            // 治癒・盾術の救命チェック（十分な高Lvなら戦死を救命できる）
            let safety_check = healing_power * 15 + shield_power * 10;
            let death_risk = rng.gen_range(1..=100);

            if (death_risk > safety_check as i32) && (self.difficulty >= QuestDifficulty::C) {
                // 難易度C以上かつ救命失敗時、1名が戦死
                let victim = members[rng.gen_range(0..members.len())];
                fallen.push(victim.id);
            }

            // 残りのメンバーは重傷（療養 5〜10日）
            for member in &members {
                if !fallen.contains(&member.id) {
                    let days = rng.gen_range(4..=8);
                    injured.push((member.id, days));
                }
            }

            let log_msg = if fallen.is_empty() {
                format!(
                    "【重傷退却】部隊『{}』は『{}』で危機に陥りましたが、決死の救護により全員が生還しました。",
                    party.name, self.title
                )
            } else {
                format!(
                    "【壊滅的被害】部隊『{}』が『{}』で部隊壊滅！ 尊い犠牲者が発生しました…",
                    party.name, self.title
                )
            };

            QuestResolution {
                outcome: QuestOutcomeType::Catastrophe,
                guild_commission: 0,
                loot_items: Vec::new(),
                fame_gain: 0,
                trust_change: -4,
                injured_member_ids: injured,
                fallen_member_ids: fallen,
                log_summary: log_msg,
            }
        }
    }

    /// 勢力・難易度・推奨スキルと成否に応じて戦利品を生成する
    pub fn generate_loot<R: Rng>(
        &self,
        outcome: QuestOutcomeType,
        rng: &mut R,
    ) -> Vec<InventoryItem> {
        generate_quest_loot(
            self.faction,
            self.difficulty,
            self.recommended_skill,
            outcome,
            rng,
        )
    }
}

// ──────────────────────────────────────────────────────────────
// クエスト戦利品ドロップテーブル（勢力・難易度・推奨スキル連動）
// ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
struct LootTemplate {
    name: &'static str,
    category: &'static str,
    base_buy_price: i64,
    base_market_price: i64,
    min_count: u32,
    max_count: u32,
    min_difficulty: QuestDifficulty,
    max_difficulty: QuestDifficulty,
}

impl LootTemplate {
    #[allow(clippy::too_many_arguments)]
    const fn new(
        name: &'static str,
        category: &'static str,
        base_buy_price: i64,
        base_market_price: i64,
        min_count: u32,
        max_count: u32,
        min_difficulty: QuestDifficulty,
        max_difficulty: QuestDifficulty,
    ) -> Self {
        Self {
            name,
            category,
            base_buy_price,
            base_market_price,
            min_count,
            max_count,
            min_difficulty,
            max_difficulty,
        }
    }

    fn matches_difficulty(&self, difficulty: QuestDifficulty) -> bool {
        difficulty >= self.min_difficulty && difficulty <= self.max_difficulty
    }
}

/// 勢力・難易度・推奨スキル・成否に応じた戦利品リストを動的に生成する
pub fn generate_quest_loot<R: Rng>(
    faction: ClientFaction,
    difficulty: QuestDifficulty,
    recommended_skill: SkillType,
    outcome: QuestOutcomeType,
    rng: &mut R,
) -> Vec<InventoryItem> {
    match outcome {
        QuestOutcomeType::Failure | QuestOutcomeType::Catastrophe => Vec::new(),
        QuestOutcomeType::Success => {
            let pool = if rng.gen_bool(0.75) {
                skill_loot_pool(recommended_skill)
            } else {
                faction_loot_pool(faction)
            };
            let template = pick_loot_template(pool, difficulty, rng);
            vec![instantiate_loot_item(template, difficulty, false, rng)]
        }
        QuestOutcomeType::GreatSuccess => {
            let primary_template =
                pick_loot_template(skill_loot_pool(recommended_skill), difficulty, rng);
            let bonus_template = pick_loot_template(faction_loot_pool(faction), difficulty, rng);
            vec![
                instantiate_loot_item(primary_template, difficulty, true, rng),
                instantiate_loot_item(bonus_template, difficulty, false, rng),
            ]
        }
    }
}

const fn difficulty_price_factor(difficulty: QuestDifficulty) -> f64 {
    match difficulty {
        QuestDifficulty::F => 0.85,
        QuestDifficulty::E => 1.15,
        QuestDifficulty::D => 0.90,
        QuestDifficulty::C => 1.25,
        QuestDifficulty::B => 0.80,
        QuestDifficulty::A => 1.20,
        QuestDifficulty::S => 1.65,
    }
}

fn pick_loot_template<R: Rng>(
    pool: &'static [LootTemplate],
    difficulty: QuestDifficulty,
    rng: &mut R,
) -> LootTemplate {
    let matching: Vec<LootTemplate> = pool
        .iter()
        .copied()
        .filter(|t| t.matches_difficulty(difficulty))
        .collect();
    if !matching.is_empty() {
        return matching[rng.gen_range(0..matching.len())];
    }

    let fallback: Vec<LootTemplate> = pool
        .iter()
        .copied()
        .filter(|t| t.min_difficulty <= difficulty)
        .collect();
    if !fallback.is_empty() {
        return fallback[rng.gen_range(0..fallback.len())];
    }

    pool[0]
}

fn instantiate_loot_item<R: Rng>(
    template: LootTemplate,
    difficulty: QuestDifficulty,
    is_great_primary: bool,
    rng: &mut R,
) -> InventoryItem {
    let base_count = rng.gen_range(template.min_count..=template.max_count);
    let count = if is_great_primary {
        base_count + 1
    } else {
        base_count
    };

    let variance = f64::from(rng.gen_range(85..=115)) / 100.0;
    let quality_bonus = if is_great_primary {
        f64::from(rng.gen_range(125..=150)) / 100.0
    } else {
        1.0
    };
    let factor = difficulty_price_factor(difficulty) * variance * quality_bonus;

    let buy_price = ((template.base_buy_price as f64) * factor).round() as i64;
    let buy_price = buy_price.max(5);
    let raw_market = ((template.base_market_price as f64) * factor).round() as i64;
    let market_price = raw_market.max(buy_price + 10);

    let name = if is_great_primary {
        format!("極上の{}", template.name)
    } else {
        template.name.to_string()
    };

    InventoryItem::new(name, template.category, count, buy_price, market_price)
}

const fn skill_loot_pool(skill: SkillType) -> &'static [LootTemplate] {
    match skill {
        SkillType::Swordsmanship
        | SkillType::Shieldwork
        | SkillType::Tactics
        | SkillType::Cooperation
        | SkillType::Mentorship => MONSTER_PART_LOOT,
        SkillType::Archery | SkillType::MartialArts => HIDE_AND_PLUME_LOOT,
        SkillType::AttackMagic | SkillType::HealingMagic | SkillType::SupportMagic => ARCANE_LOOT,
        SkillType::Scouting | SkillType::DisarmTrap => RELIC_LOOT,
        SkillType::Herbalism => HERB_LOOT,
        SkillType::Mining => ORE_LOOT,
    }
}

const fn faction_loot_pool(faction: ClientFaction) -> &'static [LootTemplate] {
    match faction {
        ClientFaction::Kingdom => KINGDOM_BONUS_LOOT,
        ClientFaction::Commerce => COMMERCE_BONUS_LOOT,
        ClientFaction::Civilian => CIVILIAN_BONUS_LOOT,
    }
}

static MONSTER_PART_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "ゴブリンの爪",
        "魔物部位",
        20,
        48,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "魔猪の牙",
        "魔物部位",
        25,
        58,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "コボルトの鉄片",
        "魔物部位",
        22,
        52,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "オークの戦斧片",
        "魔物部位",
        75,
        175,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "ワイバーンの翼膜",
        "魔物部位",
        110,
        250,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "石像鬼の魔石",
        "魔物部位",
        95,
        220,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "飛竜の剛鱗",
        "魔物部位",
        280,
        640,
        1,
        3,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "魔将の黒角",
        "魔物部位",
        360,
        820,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "古龍の逆鱗片",
        "魔物部位",
        520,
        1180,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static HIDE_AND_PLUME_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "オオカミの毛皮",
        "毛皮・皮革",
        28,
        65,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "野兎の柔毛皮",
        "毛皮・皮革",
        18,
        42,
        3,
        6,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "大猪の硬革",
        "毛皮・皮革",
        32,
        74,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "雪豹の斑毛皮",
        "毛皮・皮革",
        90,
        210,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "大鷲の風切羽",
        "毛皮・皮革",
        80,
        185,
        2,
        4,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "岩熊の剛毛皮",
        "毛皮・皮革",
        105,
        240,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "銀狼王の白毛皮",
        "毛皮・皮革",
        300,
        690,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "グリフォンの黄金羽",
        "毛皮・皮革",
        380,
        860,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "魔獣王の厚革",
        "毛皮・皮革",
        460,
        1050,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static ARCANE_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "微光の魔石片",
        "魔導素材",
        30,
        70,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "呪符の残滓",
        "魔導素材",
        24,
        55,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "小精霊の魔粉",
        "魔導素材",
        35,
        80,
        1,
        3,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "低級魔導石",
        "魔導素材",
        95,
        220,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "精霊の魔結晶",
        "魔導素材",
        120,
        275,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "封魔の銀砂",
        "魔導素材",
        85,
        195,
        2,
        4,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "上級魔導核",
        "魔導素材",
        340,
        780,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "賢者の結晶片",
        "魔導素材",
        450,
        1020,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "深淵の魔導宝珠",
        "魔導素材",
        560,
        1280,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static RELIC_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "古い銅貨の袋",
        "古代遺物",
        26,
        60,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "錆びた装飾鍵",
        "古代遺物",
        22,
        50,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "旅人の地図片",
        "古代遺物",
        30,
        68,
        1,
        3,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "古代の銀貨",
        "古代遺物",
        90,
        205,
        2,
        4,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "細工された宝箱金具",
        "古代遺物",
        110,
        255,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "遺跡の石版片",
        "古代遺物",
        130,
        295,
        1,
        2,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "王朝の金貨箱",
        "古代遺物",
        350,
        800,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "古代魔導装置の部品",
        "古代遺物",
        420,
        960,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "秘宝の封印石",
        "古代遺物",
        540,
        1220,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static HERB_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "薬草（並）",
        "薬草・植物",
        14,
        34,
        3,
        7,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "止血草の束",
        "薬草・植物",
        18,
        42,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "森の香り茸",
        "薬草・植物",
        20,
        48,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "薬草（上質）",
        "薬草・植物",
        55,
        130,
        2,
        5,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "精霊露の青葉",
        "薬草・植物",
        85,
        195,
        2,
        4,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "解毒の白根",
        "薬草・植物",
        75,
        175,
        2,
        4,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "霊薬の黄金花",
        "薬草・植物",
        260,
        600,
        1,
        3,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "月光草の雫",
        "薬草・植物",
        340,
        770,
        1,
        3,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "世界樹の若葉",
        "薬草・植物",
        480,
        1100,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static ORE_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "粗銅鉱石",
        "鉱石・金属",
        22,
        52,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "鉄鉱石の塊",
        "鉱石・金属",
        28,
        64,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "黒鉄の砂鉱",
        "鉱石・金属",
        25,
        58,
        2,
        5,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "銀鉱石の原石",
        "鉱石・金属",
        95,
        220,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "蒼鉄鉱の塊",
        "鉱石・金属",
        115,
        265,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "輝石の欠片",
        "鉱石・金属",
        130,
        300,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "ミスリル原石",
        "鉱石・金属",
        330,
        760,
        1,
        3,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "高純度魔導結晶",
        "魔導素材",
        420,
        950,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "オリハルコン鉱片",
        "鉱石・金属",
        550,
        1250,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static KINGDOM_BONUS_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "盗賊団の押収品",
        "交易品",
        35,
        85,
        1,
        3,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "騎士団の報奨銀貨",
        "貴重品",
        45,
        110,
        1,
        2,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "魔導兵器の残骸",
        "魔導素材",
        130,
        310,
        1,
        2,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "王宮感謝状の副賞",
        "貴重品",
        150,
        350,
        1,
        2,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "王国勲章用の輝石",
        "貴重品",
        420,
        980,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "王家の封印宝具",
        "古代遺物",
        600,
        1380,
        1,
        1,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static COMMERCE_BONUS_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "商会の見本香辛料",
        "交易品",
        30,
        75,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "良質な麻織物",
        "交易品",
        28,
        70,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "希少染料の壺",
        "交易品",
        120,
        290,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "北方産の琥珀玉",
        "貴重品",
        145,
        340,
        1,
        2,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "黄金航路の高級絹",
        "交易品",
        390,
        920,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "王侯御用達の宝石匣",
        "貴重品",
        580,
        1350,
        1,
        1,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

static CIVILIAN_BONUS_LOOT: &[LootTemplate] = &[
    LootTemplate::new(
        "村特産の蜂蜜壺",
        "交易品",
        22,
        55,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "里山の手作り保存食",
        "交易品",
        20,
        50,
        2,
        4,
        QuestDifficulty::F,
        QuestDifficulty::E,
    ),
    LootTemplate::new(
        "霊泉の湧水瓶",
        "薬草・植物",
        100,
        240,
        1,
        3,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "伝承の古道具",
        "古代遺物",
        120,
        280,
        1,
        2,
        QuestDifficulty::D,
        QuestDifficulty::C,
    ),
    LootTemplate::new(
        "古祠の奉納宝玉",
        "貴重品",
        360,
        840,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
    LootTemplate::new(
        "名工の秘蔵鍛造材",
        "鉱石・金属",
        480,
        1120,
        1,
        2,
        QuestDifficulty::B,
        QuestDifficulty::S,
    ),
];

// ──────────────────────────────────────────────────────────────
// クエスト自動生成（ギルドランク・勢力に応じた動的補充）
// ──────────────────────────────────────────────────────────────

/// ランクと勢力に応じてクエストを1件ランダム生成する
pub fn generate_quest<R: Rng>(id: u64, guild_rank: GuildRank, rng: &mut R) -> Quest {
    let faction = match rng.gen_range(0..3u8) {
        0 => ClientFaction::Kingdom,
        1 => ClientFaction::Commerce,
        _ => ClientFaction::Civilian,
    };
    let difficulty = pick_difficulty(guild_rank, rng);
    let (title, location, skill, reward, days) = quest_content(faction, difficulty, rng);
    Quest::new(
        id, title, faction, location, difficulty, skill, reward, days,
    )
}

fn pick_difficulty<R: Rng>(rank: GuildRank, rng: &mut R) -> QuestDifficulty {
    let weights: &[(QuestDifficulty, u32)] = match rank {
        GuildRank::F => &[
            (QuestDifficulty::F, 40),
            (QuestDifficulty::E, 50),
            (QuestDifficulty::D, 10),
        ],
        GuildRank::E => &[
            (QuestDifficulty::E, 40),
            (QuestDifficulty::D, 45),
            (QuestDifficulty::C, 15),
        ],
        GuildRank::D => &[
            (QuestDifficulty::D, 35),
            (QuestDifficulty::C, 45),
            (QuestDifficulty::B, 20),
        ],
        GuildRank::C => &[
            (QuestDifficulty::C, 30),
            (QuestDifficulty::B, 45),
            (QuestDifficulty::A, 25),
        ],
        GuildRank::B => &[
            (QuestDifficulty::B, 30),
            (QuestDifficulty::A, 45),
            (QuestDifficulty::S, 25),
        ],
        GuildRank::A | GuildRank::S => &[(QuestDifficulty::A, 30), (QuestDifficulty::S, 70)],
    };
    let total: u32 = weights.iter().map(|(_, w)| w).sum();
    let mut roll = rng.gen_range(0..total);
    for (diff, w) in weights {
        if roll < *w {
            return *diff;
        }
        roll -= w;
    }
    weights.last().unwrap().0
}

fn quest_content<R: Rng>(
    faction: ClientFaction,
    difficulty: QuestDifficulty,
    rng: &mut R,
) -> (String, String, SkillType, i64, u32) {
    let (title, location, skill) = match faction {
        ClientFaction::Kingdom => KINGDOM_QUESTS[rng.gen_range(0..KINGDOM_QUESTS.len())],
        ClientFaction::Commerce => COMMERCE_QUESTS[rng.gen_range(0..COMMERCE_QUESTS.len())],
        ClientFaction::Civilian => CIVILIAN_QUESTS[rng.gen_range(0..CIVILIAN_QUESTS.len())],
    };
    let (base_reward, base_days) = match difficulty {
        QuestDifficulty::F => (200i64, 1u32),
        QuestDifficulty::E => (500, 1),
        QuestDifficulty::D => (1200, 2),
        QuestDifficulty::C => (2800, 3),
        QuestDifficulty::B => (6000, 5),
        QuestDifficulty::A => (12000, 7),
        QuestDifficulty::S => (25000, 10),
    };
    let pct = rng.gen_range(80..=120) as i64;
    let mut reward = base_reward * pct / 100;
    // 勢力による報酬補正
    reward = match faction {
        ClientFaction::Commerce => (reward as f64 * 1.3) as i64,
        ClientFaction::Civilian => (reward as f64 * 0.7) as i64,
        ClientFaction::Kingdom => reward,
    };
    (
        title.to_string(),
        location.to_string(),
        skill,
        reward,
        base_days,
    )
}

static KINGDOM_QUESTS: &[(&str, &str, SkillType)] = &[
    (
        "ゴブリン集落の殲滅討伐",
        "南の深森",
        SkillType::Swordsmanship,
    ),
    (
        "オーク野営地への強襲作戦",
        "北部山岳地帯",
        SkillType::Tactics,
    ),
    ("ワイバーン巣への警戒任務", "王都北街道", SkillType::Archery),
    ("魔物の王城周辺調査", "旧王城廃墟", SkillType::Scouting),
    ("街道の盗賊団一掃", "南部街道", SkillType::Swordsmanship),
    (
        "魔導兵器の回収・無力化",
        "古代遺跡地下",
        SkillType::DisarmTrap,
    ),
    (
        "騎士団との合同討伐演習",
        "演習場・北郊外",
        SkillType::Tactics,
    ),
    ("国境砦の守備支援", "東部国境砦", SkillType::Shieldwork),
    ("魔将軍の部下の討伐", "霧の沼地", SkillType::AttackMagic),
    (
        "封印が解けた魔物の再封印",
        "封印の祠",
        SkillType::SupportMagic,
    ),
];

static COMMERCE_QUESTS: &[(&str, &str, SkillType)] = &[
    ("鉱山の魔物駆除と採掘再開", "東部廃鉱山", SkillType::Mining),
    ("商隊護衛（王都〜港湾）", "王都街道", SkillType::Shieldwork),
    ("希少鉱石の採掘・輸送", "銀嶺鉱山", SkillType::Mining),
    ("工房向け魔獣素材の採取", "魔の森", SkillType::Scouting),
    (
        "港湾の海賊討伐・荷物奪還",
        "南部港湾都市",
        SkillType::Swordsmanship,
    ),
    ("秘薬の原料採取（緊急）", "精霊の泉", SkillType::Herbalism),
    ("廃坑のガス噴出源の調査", "旧炭坑", SkillType::Scouting),
    ("上質毛皮の大量採取依頼", "北の狩場", SkillType::Archery),
    ("魔導石の大規模採掘調査", "魔素の渓谷", SkillType::Mining),
    ("競合商会の妨害排除", "交易路", SkillType::Tactics),
];

static CIVILIAN_QUESTS: &[(&str, &str, SkillType)] = &[
    (
        "村を脅かす魔猪の駆除",
        "農村・南の丘",
        SkillType::Swordsmanship,
    ),
    (
        "薬草の緊急採取（村の疫病）",
        "精霊の泉周辺",
        SkillType::Herbalism,
    ),
    ("子供たちの迷子捜索", "東の迷宮洞窟", SkillType::Scouting),
    (
        "大型スライムの農地侵食対策",
        "麦畑・東農村",
        SkillType::MartialArts,
    ),
    ("古い井戸の怪物退治", "西の集落", SkillType::DisarmTrap),
    (
        "学者の遺跡調査の護衛",
        "旧王都地下遺跡",
        SkillType::Scouting,
    ),
    ("牧場の家畜を狙う魔獣退治", "北牧場", SkillType::Archery),
    (
        "花祭りへの道の安全確保",
        "祭礼街道",
        SkillType::Swordsmanship,
    ),
    (
        "廃屋に住み着いたゾンビ退治",
        "廃村",
        SkillType::HealingMagic,
    ),
    ("市場の偽造品調査", "王都市場", SkillType::Scouting),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::adventurer::{Skill, Stats};
    use rand::SeedableRng;
    use rand_pcg::Pcg64;
    use std::collections::HashSet;

    #[test]
    fn test_generate_quest_loot_deterministic_and_outcome_variants() {
        let mut rng1 = Pcg64::seed_from_u64(101);
        let mut rng2 = Pcg64::seed_from_u64(101);

        let success1 = generate_quest_loot(
            ClientFaction::Commerce,
            QuestDifficulty::C,
            SkillType::Mining,
            QuestOutcomeType::Success,
            &mut rng1,
        );
        let success2 = generate_quest_loot(
            ClientFaction::Commerce,
            QuestDifficulty::C,
            SkillType::Mining,
            QuestOutcomeType::Success,
            &mut rng2,
        );
        assert_eq!(success1, success2);
        assert_eq!(success1.len(), 1);
        assert!(success1[0].count >= 1);
        assert!(success1[0].buy_price >= 5);
        assert!(success1[0].unit_profit() > 0);

        let great = generate_quest_loot(
            ClientFaction::Kingdom,
            QuestDifficulty::B,
            SkillType::Swordsmanship,
            QuestOutcomeType::GreatSuccess,
            &mut rng1,
        );
        assert_eq!(great.len(), 2);
        assert!(great[0].name.starts_with("極上の"));
        assert!(
            great
                .iter()
                .all(|item| item.count >= 1 && item.unit_profit() > 0)
        );

        assert!(
            generate_quest_loot(
                ClientFaction::Civilian,
                QuestDifficulty::D,
                SkillType::Herbalism,
                QuestOutcomeType::Failure,
                &mut rng1,
            )
            .is_empty()
        );
        assert!(
            generate_quest_loot(
                ClientFaction::Civilian,
                QuestDifficulty::D,
                SkillType::Herbalism,
                QuestOutcomeType::Catastrophe,
                &mut rng1,
            )
            .is_empty()
        );
    }

    #[test]
    fn test_generate_quest_loot_scales_with_difficulty_and_diversity() {
        let mut rng = Pcg64::seed_from_u64(42);
        let difficulties = [
            QuestDifficulty::F,
            QuestDifficulty::E,
            QuestDifficulty::D,
            QuestDifficulty::C,
            QuestDifficulty::B,
            QuestDifficulty::A,
            QuestDifficulty::S,
        ];
        let skills = [
            SkillType::Swordsmanship,
            SkillType::Archery,
            SkillType::AttackMagic,
            SkillType::Scouting,
            SkillType::Herbalism,
            SkillType::Mining,
        ];

        let mut unique_names = HashSet::new();
        let mut unique_categories = HashSet::new();

        for &faction in &ClientFaction::ALL {
            for &difficulty in &difficulties {
                for &skill in &skills {
                    let items = generate_quest_loot(
                        faction,
                        difficulty,
                        skill,
                        QuestOutcomeType::GreatSuccess,
                        &mut rng,
                    );
                    assert_eq!(items.len(), 2);
                    for item in items {
                        assert!(item.count >= 1);
                        assert!(item.buy_price >= 5);
                        assert!(item.market_price > item.buy_price);
                        unique_names.insert(item.name);
                        unique_categories.insert(item.category);
                    }
                }
            }
        }

        // 難易度・スキル・勢力の組み合わせから多様な素材・カテゴリが生成されること
        assert!(unique_names.len() >= 25);
        assert!(unique_categories.len() >= 6);

        // 難易度Fと難易度Sの単価スケール比較
        let mut low_sum = 0i64;
        let mut high_sum = 0i64;
        for _ in 0..20 {
            let low = generate_quest_loot(
                ClientFaction::Kingdom,
                QuestDifficulty::F,
                SkillType::Swordsmanship,
                QuestOutcomeType::Success,
                &mut rng,
            );
            let high = generate_quest_loot(
                ClientFaction::Kingdom,
                QuestDifficulty::S,
                SkillType::Swordsmanship,
                QuestOutcomeType::Success,
                &mut rng,
            );
            low_sum += low[0].market_price;
            high_sum += high[0].market_price;
        }
        assert!(high_sum > low_sum * 10);
    }

    #[test]
    fn test_quest_resolve_produces_dynamic_loot_for_success_and_great_success() {
        let mut rng = Pcg64::seed_from_u64(777);
        let strong_adv = Adventurer::new(
            1,
            "テスト英雄",
            "S",
            25,
            80,
            Stats::new(200, 50, 40, 30, 35, 35, 30),
            vec![Skill::new(SkillType::Herbalism, 6)],
        );
        let mut party = Party::new(1, "精鋭採取班");
        party.add_member(1).expect("Member should be added");

        // Fランク依頼は圧勝して大成功になり、2種類の戦利品が得られる
        let easy_quest = Quest::new(
            1,
            "薬草の緊急採取",
            ClientFaction::Civilian,
            "精霊の泉",
            QuestDifficulty::F,
            SkillType::Herbalism,
            200,
            1,
        );
        let great_res = easy_quest.resolve(&mut party, std::slice::from_ref(&strong_adv), &mut rng);
        assert_eq!(great_res.outcome, QuestOutcomeType::GreatSuccess);
        assert_eq!(great_res.loot_items.len(), 2);
        assert!(great_res.loot_items[0].name.starts_with("極上の"));
        assert_ne!(great_res.loot_items[1].name, "未知の宝箱の残骸");

        // Cランク依頼（目標180, 大成功270）で通常成功（戦利品1スタック）を検証
        let mid_adv = Adventurer::new(
            2,
            "中堅鉱夫",
            "C",
            24,
            78,
            Stats::new(150, 30, 25, 20, 25, 25, 20),
            vec![Skill::new(SkillType::Mining, 4)],
        );
        let mut mid_party = Party::new(2, "採掘班");
        mid_party.add_member(2).expect("Member should be added");
        let mid_quest = Quest::new(
            2,
            "銀鉱石の採掘",
            ClientFaction::Commerce,
            "銀嶺鉱山",
            QuestDifficulty::C,
            SkillType::Mining,
            2800,
            3,
        );
        let mut success_rng = Pcg64::seed_from_u64(1);
        let res = mid_quest.resolve(&mut mid_party, &[mid_adv], &mut success_rng);
        assert_eq!(res.outcome, QuestOutcomeType::Success);
        assert_eq!(res.loot_items.len(), 1);
        assert!(res.loot_items[0].unit_profit() > 0);
    }
}
