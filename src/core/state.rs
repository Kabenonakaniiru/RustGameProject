use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::adventurer::{
    Adventurer, AdventurerStatus, DeathCause, Skill, SkillType, Stats,
    generate_initial_adventurers, generate_recruit,
};
use super::audit::MonthlyAudit;
use super::finance::{
    LedgerBreakdown, LedgerEntry, LedgerKind, Staff, StaffRole, build_ledger_breakdown,
    generate_staff_candidates,
};
use super::guild_rank::{GuildRank, PromotionRequirement};
use super::inventory::{
    InventoryItem, InventoryValuation, MarketTrend, add_or_merge_inventory_item_with_capacity,
    category_multiplier, default_market_multipliers, evaluate_inventory,
    fluctuate_market_multipliers,
};
use super::meta::HallOfFameAdventurer;
use super::party::Party;
use super::quest::{
    ClientFaction, Quest, QuestDifficulty, QuestReport, generate_initial_quests, generate_quest,
};
use super::training::TrainingDojo;

pub const DAYS_PER_YEAR: u32 = 365;

/// 自動プレイや進行テストで共有する、主要進行状態のスナップショット。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameStateSnapshot {
    pub day: u32,
    pub gold: i64,
    pub guild_rank: GuildRank,
    pub reputation: u32,
    pub total_quests_completed: u32,
    pub audit_consecutive_failures: u32,
    pub inventory_count: usize,
    pub facility_levels: (u32, u32, u32),
    pub party_count: usize,
    pub staff_count: usize,
    pub game_over: bool,
    pub game_cleared: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FacilityLevels {
    #[serde(default = "default_facility_level")]
    pub headquarters: u32,
    #[serde(default = "default_facility_level")]
    pub training_dojo: u32,
    #[serde(default = "default_facility_level")]
    pub warehouse: u32,
}

const fn default_facility_level() -> u32 {
    1
}

impl Default for FacilityLevels {
    fn default() -> Self {
        Self {
            headquarters: 1,
            training_dojo: 1,
            warehouse: 1,
        }
    }
}

impl FacilityLevels {
    pub const MAX_LEVEL: u32 = 5;

    #[must_use]
    pub fn upgrade_cost(self, facility: FacilityType) -> i64 {
        let level = match facility {
            FacilityType::Headquarters => self.headquarters,
            FacilityType::TrainingDojo => self.training_dojo,
            FacilityType::Warehouse => self.warehouse,
        };
        if level >= Self::MAX_LEVEL {
            0
        } else {
            500 * i64::from(level) + 500
        }
    }

    pub const fn daily_cost(self) -> i64 {
        (self.headquarters.saturating_sub(1) * 8
            + self.training_dojo.saturating_sub(1) * 6
            + self.warehouse.saturating_sub(1) * 5) as i64
    }

    pub const fn party_limit(self) -> usize {
        (8 + self.headquarters.saturating_sub(1) * 2) as usize
    }

    pub const fn party_member_limit(self) -> usize {
        (10 + self.headquarters.saturating_sub(1) * 2) as usize
    }

    pub const fn trainee_limit(self) -> usize {
        (6 + self.training_dojo.saturating_sub(1) * 2) as usize
    }

    pub const fn warehouse_capacity(self) -> usize {
        (40 + self.warehouse.saturating_sub(1) * 20) as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacilityType {
    Headquarters,
    TrainingDojo,
    Warehouse,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocationProfile {
    pub initial_gold: i64,
    pub kingdom_trust: i32,
    pub commerce_trust: i32,
    pub civilian_trust: i32,
    pub daily_tax: i64,
    pub daily_utility: i64,
    pub preferred_category: &'static str,
    pub market_multiplier: f64,
}

impl LocationProfile {
    #[must_use]
    pub fn for_location(location: &str) -> Self {
        match location {
            "港町" => Self {
                initial_gold: 3300,
                kingdom_trust: 5,
                commerce_trust: 25,
                civilian_trust: 10,
                daily_tax: 20,
                daily_utility: 20,
                preferred_category: "交易品",
                market_multiplier: 1.10,
            },
            "辺境の砦" => Self {
                initial_gold: 3000,
                kingdom_trust: 20,
                commerce_trust: 5,
                civilian_trust: 15,
                daily_tax: 30,
                daily_utility: 18,
                preferred_category: "魔物部位",
                market_multiplier: 1.10,
            },
            "学術都市" => Self {
                initial_gold: 3200,
                kingdom_trust: 15,
                commerce_trust: 10,
                civilian_trust: 25,
                daily_tax: 20,
                daily_utility: 22,
                preferred_category: "魔導素材",
                market_multiplier: 1.10,
            },
            "交易都市" => Self {
                initial_gold: 3800,
                kingdom_trust: 10,
                commerce_trust: 25,
                civilian_trust: 15,
                daily_tax: 22,
                daily_utility: 14,
                preferred_category: "交易品",
                market_multiplier: 1.15,
            },
            _ => Self {
                initial_gold: 3500,
                kingdom_trust: 10,
                commerce_trust: 15,
                civilian_trust: 20,
                daily_tax: 25,
                daily_utility: 15,
                preferred_category: "貴重品",
                market_multiplier: 1.05,
            },
        }
    }

    fn generate_initial_inventory<R: Rng>(profile: Self, rng: &mut R) -> Vec<InventoryItem> {
        const INVENTORY_POOL: &[(&str, &str, i64, i64)] = &[
            ("ゴブリンの爪", "魔物部位", 20, 48),
            ("オオカミの毛皮", "毛皮・皮革", 28, 65),
            ("微光の魔石片", "魔導素材", 30, 70),
            ("古い銅貨の袋", "古代遺物", 26, 60),
            ("薬草（並）", "薬草・植物", 14, 34),
            ("粗銅鉱石", "鉱石・金属", 22, 52),
            ("商会の見本香辛料", "交易品", 30, 75),
            ("騎士団の報奨銀貨", "貴重品", 45, 110),
        ];

        let mut items: Vec<InventoryItem> = Vec::new();
        let preferred_index = INVENTORY_POOL
            .iter()
            .position(|item| item.1 == profile.preferred_category)
            .unwrap_or(0);
        for offset in 0..4u32 {
            let index = if offset == 0 {
                preferred_index
            } else {
                rng.gen_range(0..INVENTORY_POOL.len())
            };
            let (name, category, base_buy, base_market) = INVENTORY_POOL[index];
            let count = rng.gen_range(2..=8);
            let variance = f64::from(rng.gen_range(90..=115)) / 100.0;
            let buy = ((base_buy as f64) * variance).round() as i64;
            let market = ((base_market as f64) * variance).round() as i64;
            add_or_merge_inventory_item_with_capacity(
                &mut items,
                InventoryItem::new(name, category, count, buy.max(5), market.max(buy + 10)),
                40,
            );
        }
        items
    }

    fn generate_initial_staff<R: Rng>(rng: &mut R) -> Vec<Staff> {
        const NAME_POOL: &[&str] = &["マルタ", "トマス", "セリア", "リコ", "ヘレン", "ダン"];
        const ROLES: &[&str] = &["受付主任", "倉庫番・鑑定士", "事務・会計係"];

        let mut names: Vec<&str> = NAME_POOL.to_vec();
        names.shuffle(rng);
        let mut staff = Vec::with_capacity(3);
        for (role, name) in ROLES.iter().zip(names) {
            staff.push(Staff::new(name, *role, rng.gen_range(28..=45)));
        }
        staff
    }

    #[must_use]
    pub fn starter_inventory_item(self) -> InventoryItem {
        match self.preferred_category {
            "魔物部位" => InventoryItem::new("ゴブリンの爪", "魔物部位", 8, 30, 65),
            "交易品" => InventoryItem::new("商会の見本香辛料", "交易品", 6, 35, 75),
            "魔導素材" => InventoryItem::new("微光の魔石片", "魔導素材", 6, 30, 70),
            _ => InventoryItem::new("王宮勲章用の輝石", "貴重品", 2, 420, 980),
        }
    }
}

fn default_rng() -> Pcg64 {
    Pcg64::seed_from_u64(42)
}

const fn default_next_id() -> u64 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GameState {
    // ギルド基本プロファイル（初期設定で決定）
    pub guild_name: String,
    pub master_name: String,
    pub location: String,

    // 基本ステータス
    pub gold: i64,
    pub day: u32,
    pub guild_rank: GuildRank,
    pub reputation: u32, // 総合名声（Guild Fame）

    // 発注勢力ごとの信頼度（-100 〜 +100）
    pub faction_trust: HashMap<ClientFaction, i32>,

    // 支出設定（日額）
    pub daily_tax: i64,     // 固定資産税
    pub daily_utility: i64, // 光熱費

    // 各種エンティティ
    pub adventurers: Vec<Adventurer>,
    pub parties: Vec<Party>,
    pub inventory: Vec<InventoryItem>,
    // カテゴリ別の市場相場倍率（1.00 = 平常、日次で緩やかに変動）
    #[serde(default = "default_market_multipliers")]
    pub market_multipliers: HashMap<String, f64>,
    pub quests: Vec<Quest>,
    pub staff_list: Vec<Staff>,
    #[serde(default)]
    pub pending_staff_candidates: Vec<Staff>,
    #[serde(default)]
    pub facility_levels: FacilityLevels,
    pub training_dojo: TrainingDojo,
    pub hall_of_fame: Vec<HallOfFameAdventurer>,

    // 累積収支記録
    pub total_sales_revenue: i64,
    pub total_commission: i64,
    pub total_expenses: i64,

    // 収支台帳（全取引の履歴）
    #[serde(default)]
    pub ledger: Vec<LedgerEntry>,

    // ギルド全体のクエスト完了累計
    pub total_quests_completed: u32,

    // 直近のクエスト完了報告（UI通知用）
    #[serde(default)]
    pub latest_quest_reports: Vec<QuestReport>,

    // 未確認の新規クエスト件数（掲示板通知用）
    #[serde(default)]
    pub unconfirmed_new_quests: u32,

    // 冒険者志願者キュー（プレイヤーが採用/見送りを選択する）
    #[serde(default)]
    pub pending_recruits: Vec<Adventurer>,

    // エンティティID採番カウンタ
    #[serde(default = "default_next_id")]
    pub next_entity_id: u64,

    // 月次監査
    pub audit: MonthlyAudit,

    // ゲーム進行フラグ
    pub game_over: bool,
    pub game_cleared: bool,

    // 決定論的乱数シード & RNG
    pub rng_seed: u64,
    #[serde(skip, default = "default_rng")]
    pub rng: Pcg64,

    // イベントログ
    pub logs: Vec<String>,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new_default()
    }
}

impl GameState {
    /// 日次経済・進行ゲートで使用する主要状態のスナップショットを返す。
    #[must_use]
    pub const fn simulation_snapshot(&self) -> GameStateSnapshot {
        GameStateSnapshot {
            day: self.day,
            gold: self.gold,
            guild_rank: self.guild_rank,
            reputation: self.reputation,
            total_quests_completed: self.total_quests_completed,
            audit_consecutive_failures: self.audit.consecutive_failures,
            inventory_count: self.inventory.len(),
            facility_levels: (
                self.facility_levels.headquarters,
                self.facility_levels.training_dojo,
                self.facility_levels.warehouse,
            ),
            party_count: self.parties.len(),
            staff_count: self.staff_list.len(),
            game_over: self.game_over,
            game_cleared: self.game_cleared,
        }
    }

    pub const fn acknowledge_new_quests(&mut self) {
        self.unconfirmed_new_quests = 0;
    }

    fn record_transaction(&mut self, kind: LedgerKind, amount: i64) {
        match kind {
            LedgerKind::Commission => {
                self.gold += amount;
                self.total_commission += amount;
            }
            LedgerKind::SalesRevenue => {
                self.gold += amount;
                self.total_sales_revenue += amount;
            }
            LedgerKind::Tribute | LedgerKind::DailyExpense | LedgerKind::FacilityInvestment => {
                self.gold -= amount;
                self.total_expenses += amount;
            }
        }
        self.ledger.push(LedgerEntry::new(self.day, kind, amount));
    }

    pub(super) const fn alloc_entity_id(&mut self) -> u64 {
        let id = self.next_entity_id;
        self.next_entity_id += 1;
        id
    }

    /// 新規ゲームの初期状態を生成
    pub fn new_default() -> Self {
        let rng = Pcg64::seed_from_u64(42);

        // 初期冒険者（スキル制・能力値・年齢）
        let adventurers = vec![
            Adventurer::new(
                1,
                "アレン",
                "C",
                24,
                78,
                Stats::new(120, 22, 18, 8, 16, 14, 15),
                vec![
                    Skill::new(SkillType::Swordsmanship, 4),
                    Skill::new(SkillType::Tactics, 2),
                    Skill::new(SkillType::Cooperation, 2),
                ],
            ),
            Adventurer::new(
                2,
                "エレナ",
                "C",
                22,
                82,
                Stats::new(85, 8, 10, 28, 14, 16, 10),
                vec![
                    Skill::new(SkillType::AttackMagic, 4),
                    Skill::new(SkillType::HealingMagic, 3),
                    Skill::new(SkillType::SupportMagic, 2),
                ],
            ),
            Adventurer::new(
                3,
                "ボリス",
                "D",
                28,
                75,
                Stats::new(160, 26, 25, 6, 8, 10, 8),
                vec![
                    Skill::new(SkillType::Shieldwork, 3),
                    Skill::new(SkillType::MartialArts, 2),
                ],
            ),
            Adventurer::new(
                4,
                "リナ",
                "D",
                19,
                80,
                Stats::new(95, 12, 11, 14, 24, 22, 9),
                vec![
                    Skill::new(SkillType::Scouting, 3),
                    Skill::new(SkillType::DisarmTrap, 3),
                    Skill::new(SkillType::Archery, 2),
                ],
            ),
            Adventurer::new(
                5,
                "クルト",
                "E",
                17,
                85,
                Stats::new(90, 14, 12, 10, 16, 18, 7),
                vec![
                    Skill::new(SkillType::Herbalism, 2),
                    Skill::new(SkillType::Archery, 1),
                ],
            ),
        ];

        // 初期部隊（例: アレン隊）
        let mut first_party = Party::new(1, "第一遊撃小隊");
        let _ = first_party.add_member(1); // アレン
        let _ = first_party.add_member(2); // エレナ
        let _ = first_party.add_member(3); // ボリス
        let _ = first_party.add_member(4); // リナ

        let mut faction_trust = HashMap::new();
        faction_trust.insert(ClientFaction::Kingdom, 10);
        faction_trust.insert(ClientFaction::Commerce, 15);
        faction_trust.insert(ClientFaction::Civilian, 20);

        let inventory = vec![
            InventoryItem::new("ゴブリンの爪", "魔物部位", 12, 30, 65),
            InventoryItem::new("低級魔導石", "魔導素材", 5, 150, 320),
            InventoryItem::new("薬草（上質）", "薬草・植物", 20, 20, 50),
            InventoryItem::new("オオカミの毛皮", "毛皮・皮革", 4, 80, 180),
        ];

        let quests = vec![
            Quest::new(
                1,
                "ゴブリンの森の掃討",
                ClientFaction::Civilian,
                "南の森林",
                QuestDifficulty::D,
                SkillType::Swordsmanship,
                800,
                1,
            ),
            Quest::new(
                2,
                "コボルトの鉱山調査",
                ClientFaction::Commerce,
                "東部廃鉱山",
                QuestDifficulty::D,
                SkillType::Scouting,
                1200,
                2,
            ),
            Quest::new(
                3,
                "ワイバーン警戒任務",
                ClientFaction::Kingdom,
                "北の岩山街道",
                QuestDifficulty::C,
                SkillType::Archery,
                2500,
                3,
            ),
            Quest::new(
                4,
                "上級薬草の緊急採取依頼",
                ClientFaction::Civilian,
                "精霊の泉周辺",
                QuestDifficulty::E,
                SkillType::Herbalism,
                400,
                1,
            ),
            Quest::new(
                5,
                "古代遺跡地下の探索",
                ClientFaction::Kingdom,
                "旧王都地下遺跡",
                QuestDifficulty::B,
                SkillType::DisarmTrap,
                6000,
                5,
            ),
        ];

        let staff_list = vec![
            Staff::new("マルタ", "受付主任", 40),
            Staff::new("トマス", "倉庫番・鑑定士", 35),
            Staff::new("セリア", "事務・会計係", 30),
        ];

        let logs = vec![
            "【ギルド業務日誌】本日の業務を開始しました。".to_string(),
            "【通達】固定資産税・光熱費・職員給与は毎日自動引き落としされます。".to_string(),
            "【新体制】スキル制および最大10名編成の連携システムが始動しました。".to_string(),
        ];

        Self {
            guild_name: "冒険者ギルド".to_string(),
            master_name: "ギルドマスター".to_string(),
            location: "王都".to_string(),
            gold: 3500,
            day: 1,
            guild_rank: GuildRank::F,
            reputation: 45,
            faction_trust,
            daily_tax: 25,
            daily_utility: 15,
            adventurers,
            parties: vec![first_party],
            inventory,
            market_multipliers: default_market_multipliers(),
            quests,
            staff_list,
            pending_staff_candidates: vec![
                Staff::new("ミレア", "補助受付", 28),
                Staff::new("オリバー", "倉庫番・鑑定士", 42),
                Staff::new("ニナ", "事務・会計係", 36),
            ],
            facility_levels: FacilityLevels::default(),
            training_dojo: TrainingDojo::new(),
            hall_of_fame: Vec::new(),
            total_sales_revenue: 0,
            total_commission: 0,
            total_expenses: 0,
            ledger: Vec::new(),
            total_quests_completed: 0,
            latest_quest_reports: Vec::new(),
            unconfirmed_new_quests: 0,
            pending_recruits: Vec::new(),
            next_entity_id: 100,
            audit: MonthlyAudit::new(),
            game_over: false,
            game_cleared: false,
            rng_seed: 42,
            rng,
            logs,
        }
    }

    /// 初期設定プロファイルを指定してゲーム状態を生成
    pub fn new_with_profile(
        guild_name: impl Into<String>,
        master_name: impl Into<String>,
        location: impl Into<String>,
        seed: u64,
    ) -> Self {
        let guild_name = guild_name.into();
        let master_name = master_name.into();
        let location = location.into();
        let location_profile = LocationProfile::for_location(&location);

        let mut state = Self::new_default();
        state.guild_name = guild_name;
        state.master_name = master_name;
        state.location.clone_from(&location);
        state.gold = location_profile.initial_gold;
        state.daily_tax = location_profile.daily_tax;
        state.daily_utility = location_profile.daily_utility;
        state
            .faction_trust
            .insert(ClientFaction::Kingdom, location_profile.kingdom_trust);
        state
            .faction_trust
            .insert(ClientFaction::Commerce, location_profile.commerce_trust);
        state
            .faction_trust
            .insert(ClientFaction::Civilian, location_profile.civilian_trust);
        state.market_multipliers.insert(
            location_profile.preferred_category.to_string(),
            location_profile.market_multiplier,
        );
        state.rng_seed = seed;
        state.rng = Pcg64::seed_from_u64(seed);
        state.adventurers = generate_initial_adventurers(&location, &mut state.rng);
        state.parties = Vec::new();
        let mut first_party = Party::new(1, "第一遊撃小隊");
        for adventurer_id in 1..=4u64 {
            let _ = first_party.add_member(adventurer_id);
        }
        state.parties.push(first_party);
        state.inventory =
            LocationProfile::generate_initial_inventory(location_profile, &mut state.rng);
        state.quests = generate_initial_quests(&location, state.guild_rank, &mut state.rng);
        state.staff_list = LocationProfile::generate_initial_staff(&mut state.rng);
        state.pending_staff_candidates = generate_staff_candidates(&mut state.rng);

        // 初期ログをプレイヤープロファイルに合わせて差し替え
        state.logs = vec![
            format!(
                "【開業】『{}』が{}にて営業を開始しました。",
                state.guild_name, state.location
            ),
            format!(
                "【着任】ギルドマスター {} が経営の指揮を執ります。",
                state.master_name
            ),
            "【通達】固定資産税・光熱費・職員給与は毎日自動引き落としされます。".to_string(),
            "【新体制】スキル制および最大10名編成の連携システムが始動しました。".to_string(),
        ];

        state
    }

    /// 現在の経過年（1年 = 365日）
    pub const fn current_year(&self) -> u32 {
        ((self.day.saturating_sub(1)) / DAYS_PER_YEAR) + 1
    }

    /// 年内の経過日数（1〜365日）
    pub const fn day_of_year(&self) -> u32 {
        ((self.day.saturating_sub(1)) % DAYS_PER_YEAR) + 1
    }

    /// 職員人件費の日額合計
    pub fn daily_staff_salary(&self) -> i64 {
        self.staff_list.iter().map(|s| s.salary).sum()
    }

    pub fn staff_role_count(&self, role: StaffRole) -> u32 {
        self.staff_list
            .iter()
            .filter(|staff| staff.role_kind() == role)
            .count() as u32
    }

    pub const fn party_limit(&self) -> usize {
        self.facility_levels.party_limit()
    }

    pub const fn party_member_limit(&self) -> usize {
        self.facility_levels.party_member_limit()
    }

    pub const fn trainee_limit(&self) -> usize {
        self.facility_levels.trainee_limit()
    }

    pub const fn warehouse_capacity(&self) -> usize {
        self.facility_levels.warehouse_capacity()
    }

    pub fn facility_upgrade_cost(&self, facility: FacilityType) -> i64 {
        self.facility_levels.upgrade_cost(facility)
    }

    pub fn upgrade_facility(&mut self, facility: FacilityType) -> Result<i64, &'static str> {
        let level = match facility {
            FacilityType::Headquarters => self.facility_levels.headquarters,
            FacilityType::TrainingDojo => self.facility_levels.training_dojo,
            FacilityType::Warehouse => self.facility_levels.warehouse,
        };
        if level >= FacilityLevels::MAX_LEVEL {
            return Err("施設は最大レベルです");
        }
        let cost = self.facility_levels.upgrade_cost(facility);
        if self.gold < cost {
            return Err("拡張費用が不足しています");
        }
        self.record_transaction(LedgerKind::FacilityInvestment, cost);
        match facility {
            FacilityType::Headquarters => self.facility_levels.headquarters += 1,
            FacilityType::TrainingDojo => self.facility_levels.training_dojo += 1,
            FacilityType::Warehouse => self.facility_levels.warehouse += 1,
        }
        let name = match facility {
            FacilityType::Headquarters => "本拠点",
            FacilityType::TrainingDojo => "訓練所",
            FacilityType::Warehouse => "倉庫",
        };
        self.training_dojo.max_trainees = self.trainee_limit();
        self.add_log(format!(
            "【施設拡張】{name} をレベルアップし、拡張費 {cost}G を支払いました。",
        ));
        Ok(cost)
    }

    /// 採用候補を現在のシードから再生成する。
    pub fn refresh_staff_candidates(&mut self) {
        self.pending_staff_candidates = generate_staff_candidates(&mut self.rng);
        self.add_log("【人材紹介】新しい職員採用候補が集まりました。".to_string());
    }

    /// 候補インデックスから職員を雇用する。
    pub fn hire_staff(&mut self, candidate_idx: usize) -> Result<(), &'static str> {
        let candidate = self
            .pending_staff_candidates
            .get(candidate_idx)
            .cloned()
            .ok_or("採用候補が見つかりません")?;
        if self
            .staff_list
            .iter()
            .any(|staff| staff.name == candidate.name)
        {
            return Err("同名の職員が既に在籍しています");
        }
        let name = candidate.name.clone();
        let role = candidate.role.clone();
        let salary = candidate.salary;
        self.staff_list.push(candidate);
        self.pending_staff_candidates.remove(candidate_idx);
        self.add_log(format!(
            "【職員採用】{name} を{role}として雇用しました（日給: {salary}G）。"
        ));
        Ok(())
    }

    /// 在籍職員インデックスを解雇する。
    pub fn dismiss_staff(&mut self, staff_idx: usize) -> Result<(), &'static str> {
        let staff = self
            .staff_list
            .get(staff_idx)
            .cloned()
            .ok_or("職員が見つかりません")?;
        self.staff_list.remove(staff_idx);
        self.pending_staff_candidates.push(Staff::new(
            staff.name.clone(),
            staff.role.clone(),
            staff.salary,
        ));
        self.add_log(format!(
            "【職員解雇】{} を解雇しました（日給: {}G）。",
            staff.name, staff.salary
        ));
        Ok(())
    }

    pub fn quest_board_limit(&self) -> usize {
        8 + usize::try_from(self.staff_role_count(StaffRole::Reception) * 2).unwrap_or(0)
    }

    pub fn recruit_probability_bonus(&self) -> u32 {
        self.staff_role_count(StaffRole::Reception) * 10
    }

    pub fn appraiser_sales_multiplier(&self) -> f64 {
        1.0 + f64::from(self.staff_role_count(StaffRole::Appraiser)) * 0.05
    }

    pub fn effective_tribute(&self, base_tribute: i64) -> i64 {
        let discount = f64::from(self.staff_role_count(StaffRole::Accountant)).mul_add(0.10, 0.0);
        ((base_tribute as f64) * (1.0 - discount.min(0.30))).round() as i64
    }

    fn staff_expense_reduction(&self) -> i64 {
        let base_expenses = self.daily_tax
            + self.daily_utility
            + self.facility_levels.daily_cost()
            + self.daily_staff_salary()
            + self.training_dojo.daily_salary_total();
        let rate = f64::from(self.staff_role_count(StaffRole::Accountant)) * 0.05;
        (base_expenses as f64 * rate.min(0.20)).round() as i64
    }

    /// 1日あたりの固定支出合計（税＋光熱費＋職員給＋道場教官給）
    pub fn daily_total_expenses(&self) -> i64 {
        let base_expenses = self.daily_tax
            + self.daily_utility
            + self.facility_levels.daily_cost()
            + self.daily_staff_salary()
            + self.training_dojo.daily_salary_total();
        (base_expenses - self.staff_expense_reduction()).max(0)
    }

    /// 指定カテゴリの現在市場相場倍率を取得する（未登録は 1.00）
    pub fn market_multiplier(&self, category: &str) -> f64 {
        category_multiplier(&self.market_multipliers, category)
    }

    /// 指定カテゴリの現在市場相場トレンドを取得する
    pub fn market_trend(&self, category: &str) -> MarketTrend {
        MarketTrend::from_multiplier(self.market_multiplier(category))
    }

    /// 指定アイテムの現在相場を反映した1個あたりの実売却単価を取得する
    pub fn effective_item_sell_price(&self, item: &InventoryItem) -> i64 {
        item.effective_market_price(self.market_multiplier(&item.category))
    }

    /// 現在の相場倍率を反映した倉庫在庫全体の評価サマリーを取得する
    pub fn inventory_valuation(&self) -> InventoryValuation {
        evaluate_inventory(&self.inventory, &self.market_multipliers)
    }

    /// 収支台帳（旧セーブ互換フォールバック付き）から種別ごとの全期間累計内訳を算出する
    pub fn ledger_breakdown(&self) -> LedgerBreakdown {
        build_ledger_breakdown(
            &self.ledger,
            self.total_commission,
            self.total_sales_revenue,
            self.total_expenses,
        )
    }

    /// 1日進める処理（経費、クエスト進行、訓練、加齢・老衰、月次監査、昇格判定）
    pub fn advance_day(&mut self) {
        // ゲーム終了状態なら進行しない
        if self.game_over || self.game_cleared {
            return;
        }

        self.day += 1;

        // 1. 固定費用の支払い
        let expense = self.daily_total_expenses();
        self.record_transaction(LedgerKind::DailyExpense, expense);

        self.add_log(format!(
            "【{}日目 ({}年目 {}日)】固定経費計 {}G を支払いました。",
            self.day,
            self.current_year(),
            self.day_of_year(),
            expense
        ));

        // 2. 負傷療養者の回復処理
        let mut recovered_names = Vec::new();
        for adv in &mut self.adventurers {
            if let AdventurerStatus::Injured { days_remaining } = adv.status {
                if days_remaining > 1 {
                    adv.status = AdventurerStatus::Injured {
                        days_remaining: days_remaining - 1,
                    };
                } else {
                    adv.status = AdventurerStatus::Standby;
                    recovered_names.push(adv.name.clone());
                }
            }
        }
        for name in recovered_names {
            self.add_log(format!(
                "【療養完了】{name} の負傷が完治し、前線へ復帰しました！"
            ));
        }

        // 3. 訓練所での日次修練処理
        let dojo_msgs = self
            .training_dojo
            .process_daily_training(&mut self.adventurers);
        for msg in dojo_msgs {
            self.add_log(msg);
        }

        // 4. クエストの進行・完了撤去・未受注期限切れ取り下げ
        let mut completed_quest_ids = Vec::new();
        let mut expired_quest_ids = Vec::new();

        for quest in &mut self.quests {
            if quest.is_dispatched {
                if quest.days_remaining > 1 {
                    quest.days_remaining -= 1;
                } else {
                    completed_quest_ids.push(quest.id);
                }
            } else if quest.days_until_expiry > 1 {
                quest.days_until_expiry -= 1;
            } else {
                expired_quest_ids.push(quest.id);
            }
        }

        for quest_id in completed_quest_ids {
            self.resolve_completed_quest(quest_id);
        }

        if !expired_quest_ids.is_empty() {
            let mut expired_titles = Vec::new();
            self.quests.retain(|quest| {
                if expired_quest_ids.contains(&quest.id) {
                    expired_titles.push(quest.title.clone());
                    false
                } else {
                    true
                }
            });
            for title in expired_titles {
                self.add_log(format!(
                    "【依頼取消】クエスト『{title}』は掲示期限切れのため取り下げられました。"
                ));
            }
        }

        // 5. 1年経過（新年に突入したタイミング）の加齢・老衰処理
        if (self.day - 1).is_multiple_of(DAYS_PER_YEAR) && self.day > 1 {
            self.process_yearly_aging();
        }

        // 6. 月次監査（30日ごと）
        if self.audit.is_audit_due(self.day) {
            self.process_monthly_audit();
        }

        // 7. ランク昇格チェック（監査合格後に判定）
        if !self.game_over {
            self.check_promotion();
        }

        // 8. クエスト自動補充（5日ごと・上限8件）
        if self.day.is_multiple_of(5) {
            self.refill_quests();
        }

        // 9. 冒険者志願者の自動生成（7日ごと・上限3名待機）
        if self.day.is_multiple_of(7) {
            self.maybe_generate_recruit();
        }

        // 10. 職員採用候補の定期更新
        if self.day.is_multiple_of(10) {
            self.refresh_staff_candidates();
        }

        // 11. 市場相場の日次変動
        fluctuate_market_multipliers(&mut self.market_multipliers, &mut self.rng);
    }

    /// クエスト完了の判定・報酬精算・負傷戦死処理・掲示板からの撤去
    fn resolve_completed_quest(&mut self, quest_id: u64) {
        let Some(quest_pos) = self.quests.iter().position(|q| q.id == quest_id) else {
            return;
        };
        let mut quest = self.quests.remove(quest_pos);
        quest.is_dispatched = false;
        quest.days_remaining = 0;
        let party_id = quest.assigned_party_id.take();
        let _ = quest.assigned_party_name.take();
        let quest_title = quest.title.clone();
        let quest_faction = quest.faction;

        let party_idx = party_id.and_then(|id| self.parties.iter().position(|p| p.id == id));

        if let Some(p_idx) = party_idx {
            let battle_member_ids = self.parties[p_idx].member_ids.clone();
            let resolution = {
                let party = &mut self.parties[p_idx];
                party.completed_quests += 1;
                quest.resolve(party, &self.adventurers, &mut self.rng)
            };

            // 手数料・名声・信頼度の反映
            if resolution.guild_commission > 0 {
                self.record_transaction(LedgerKind::Commission, resolution.guild_commission);
            }
            self.reputation += resolution.fame_gain;

            // クエスト完了カウント（成功以上）
            if resolution.guild_commission > 0 {
                self.total_quests_completed += 1;
                self.audit.record_quest_completion();
            }

            let current_trust = self.faction_trust.entry(quest_faction).or_insert(0);
            *current_trust = (*current_trust + resolution.trust_change).clamp(-100, 100);

            // 戦利品の入庫（同名・同カテゴリはスタック統合）
            let mut loot_items = Vec::new();
            for item in resolution.loot_items {
                loot_items.push(item.name.clone());
                let warehouse_capacity = self.warehouse_capacity();
                if !add_or_merge_inventory_item_with_capacity(
                    &mut self.inventory,
                    item,
                    warehouse_capacity,
                ) {
                    self.add_log("【倉庫満杯】倉庫容量を超える戦利品は入庫できませんでした。");
                }
            }

            // ログ記録
            self.add_log(&resolution.log_summary);

            // 負傷者の反映
            let mut injured_names = Vec::new();
            let mut injured_logs = Vec::new();
            for (adv_id, days) in resolution.injured_member_ids {
                if let Some(adv) = self.adventurers.iter_mut().find(|a| a.id == adv_id) {
                    adv.status = AdventurerStatus::Injured {
                        days_remaining: days,
                    };
                    injured_names.push((adv.name.clone(), days));
                    injured_logs.push(format!(
                        "【療養入院】{} はクエストでの負傷により {} 日間の療養に入ります。",
                        adv.name, days
                    ));
                }
            }
            for log in injured_logs {
                self.add_log(log);
            }

            // 戦死者の反映
            let mut fallen_names = Vec::new();
            let mut fallen_logs = Vec::new();
            for &adv_id in &resolution.fallen_member_ids {
                if let Some(pos) = self.adventurers.iter().position(|a| a.id == adv_id) {
                    let adv = &mut self.adventurers[pos];
                    fallen_names.push(adv.name.clone());
                    adv.status = AdventurerStatus::Fallen {
                        cause: DeathCause::KilledInAction(quest_title.clone()),
                        day: self.day,
                    };
                    fallen_logs.push(format!(
                        "【哀悼】冒険者 {} は任務『{}』にて名誉の戦死を遂げました…",
                        adv.name, quest_title
                    ));

                    // 殿堂入り
                    let hall_entry = HallOfFameAdventurer::from_adventurer(
                        adv,
                        format!("戦死（{quest_title}）"),
                        self.day,
                    );
                    self.hall_of_fame.push(hall_entry);

                    // パーティから除外
                    self.parties[p_idx].remove_member(adv_id);
                }
            }
            for log in fallen_logs {
                self.add_log(log);
            }

            // クエスト成否・難易度に応じた実戦経験値を生還メンバーへ付与
            let battle_exp = quest.battle_exp_amount(resolution.outcome);
            let recommended_skill = quest.recommended_skill;
            let fallen_ids = resolution
                .fallen_member_ids
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>();
            let mut growth_logs = Vec::new();

            for member_id in battle_member_ids {
                if fallen_ids.contains(&member_id) {
                    continue;
                }
                if let Some(adv) = self.adventurers.iter_mut().find(|a| a.id == member_id) {
                    adv.completed_quests = adv.completed_quests.saturating_add(1);

                    let recommended_old_level = adv.skill_level(recommended_skill);
                    let recommended_leveled = adv.gain_skill_exp(recommended_skill, battle_exp);
                    if recommended_leveled {
                        growth_logs.push(format!(
                            "【スキル成長】{} の『{}』が Lv{} から Lv{} に上昇しました！",
                            adv.name,
                            recommended_skill.name(),
                            recommended_old_level,
                            adv.skill_level(recommended_skill)
                        ));
                    }

                    let used_skill_types = adv
                        .skills
                        .iter()
                        .map(|skill| skill.skill_type)
                        .filter(|skill_type| *skill_type != recommended_skill)
                        .collect::<Vec<_>>();
                    for skill_type in used_skill_types {
                        let old_level = adv.skill_level(skill_type);
                        let leveled = adv.gain_skill_exp(skill_type, battle_exp / 3);
                        if leveled {
                            growth_logs.push(format!(
                                "【スキル成長】{} の『{}』が Lv{} から Lv{} に上昇しました！",
                                adv.name,
                                skill_type.name(),
                                old_level,
                                adv.skill_level(skill_type)
                            ));
                        }
                    }

                    if let Some((old_rank, new_rank)) = adv.update_rank_by_progress() {
                        growth_logs.push(format!(
                            "【ランク昇格】{} が {} ランクから {} ランクへ昇格しました！",
                            adv.name, old_rank, new_rank
                        ));
                    }
                }
            }
            for log in growth_logs {
                self.add_log(log);
            }

            // 無事なメンバーは待機中に復帰
            for &m_id in &self.parties[p_idx].member_ids {
                if let Some(adv) = self.adventurers.iter_mut().find(|a| a.id == m_id)
                    && matches!(adv.status, AdventurerStatus::OnQuest { quest_id: qid } if qid == quest_id)
                {
                    adv.status = AdventurerStatus::Standby;
                }
            }

            // 直近のクエスト完了報告を記録（UI通知用）
            let party_name = self.parties[p_idx].name.clone();
            self.latest_quest_reports.push(QuestReport {
                quest_title,
                party_name,
                outcome: resolution.outcome,
                commission: resolution.guild_commission,
                fame_gain: resolution.fame_gain,
                trust_change: resolution.trust_change,
                loot_items,
                injured_names,
                fallen_names,
                log_summary: resolution.log_summary,
                completed_day: self.day,
            });
        }
    }

    /// 年末の加齢・衰退・老衰処理
    fn process_yearly_aging(&mut self) {
        let current_yr = self.current_year();
        self.add_log(format!(
            "【年末】第 {current_yr} 年が経過しました。ギルド員全員が1歳加齢します。"
        ));

        let mut deceased_info = Vec::new();

        for adv in &mut self.adventurers {
            adv.age_one_year();

            // 寿命チェック
            if adv.age >= adv.natural_lifespan
                && !matches!(adv.status, AdventurerStatus::Fallen { .. })
            {
                deceased_info.push((adv.id, adv.name.clone(), adv.age));
            }
        }

        for (id, name, age) in deceased_info {
            if let Some(adv) = self.adventurers.iter_mut().find(|a| a.id == id) {
                adv.status = AdventurerStatus::Fallen {
                    cause: DeathCause::NaturalDeath,
                    day: self.day,
                };
                let hall_entry = HallOfFameAdventurer::from_adventurer(adv, "老衰永眠", self.day);
                self.hall_of_fame.push(hall_entry);
            }
            self.add_log(format!(
                "【老衰永眠】長年ギルドに貢献した {name} が天寿を全うし、永眠しました（享年{age}）。"
            ));

            // パーティや訓練所からの除外
            for party in &mut self.parties {
                party.remove_member(id);
            }
            self.training_dojo.remove_trainee(id);

            // 教官職からも退任
            if let Some(pos) = self
                .training_dojo
                .instructors
                .iter()
                .position(|i| i.adventurer_id == Some(id))
            {
                let inst = self.training_dojo.instructors.remove(pos);
                self.add_log(format!(
                    "【教官退任】天寿を全うされたため、{} が訓練所の教官職を退任しました。",
                    inst.name
                ));
            }
        }
    }

    /// 月次監査の実行・上納金引き落とし・ゲームオーバー判定
    pub fn process_monthly_audit(&mut self) {
        let tribute_required = self.effective_tribute(self.guild_rank.monthly_tribute());
        let report = self.audit.execute_audit_with_tribute(
            self.day,
            self.guild_rank,
            self.gold,
            tribute_required,
        );

        // 上納金の控除
        if report.tribute_paid > 0 {
            self.record_transaction(LedgerKind::Tribute, report.tribute_paid);
        }

        self.add_log(report.message);

        // 連続未達によるゲームオーバー判定
        if self.audit.is_game_over() {
            self.game_over = true;
            self.add_log("【認可取消・ゲームオーバー】月次監査の連続未達により冒険者連盟からのギルド営業認可が取り消されました…");
        }
    }

    /// ギルドランク昇格の判定と処理
    pub fn check_promotion(&mut self) {
        if let Some(next_rank) = self.guild_rank.next_rank()
            && let Some(req) = PromotionRequirement::for_rank(next_rank)
            && req.is_met(
                self.reputation,
                &self.faction_trust,
                self.total_quests_completed,
                self.day,
            )
        {
            let prev_rank = self.guild_rank;
            self.guild_rank = next_rank;

            self.add_log(format!(
                        "【ギルド昇格！】ギルドランクが {} から {} へ昇格しました！連盟からの信頼がさらに厚くなりました。",
                        prev_rank.display_name(),
                        next_rank.display_name()
                    ));

            // Sランク（最高峰）到達でゲームクリア
            if next_rank == GuildRank::S {
                self.game_cleared = true;
                self.add_log("【祝・ゲームクリア】伝説のSランクギルドへ到達しました！歴史にその名を刻み、エンディングを迎えます。");
            }
        }
    }

    /// 新規部隊（パーティ）を結成する
    pub fn create_party(&mut self, name: impl Into<String>) -> Result<u64, &'static str> {
        let name_str = name.into();
        let trimmed = name_str.trim();
        if trimmed.is_empty() {
            return Err("部隊名を入力してください");
        }
        let party_limit = self.party_limit();
        if self.parties.len() >= party_limit {
            return Err("部隊数が施設の上限に達しています");
        }

        let new_id = self.parties.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        let party = Party::new(new_id, trimmed);
        self.parties.push(party);
        self.add_log(format!(
            "【部隊結成】新たな部隊『{trimmed}』が結成されました。"
        ));
        Ok(new_id)
    }

    /// 部隊（パーティ）を解散する
    pub fn disband_party(&mut self, party_id: u64) -> Result<(), &'static str> {
        if self.is_party_on_quest(party_id) {
            return Err("出撃中の部隊は解散できません");
        }

        let pos = self
            .parties
            .iter()
            .position(|p| p.id == party_id)
            .ok_or("部隊が見つかりません")?;

        let party_name = self.parties[pos].name.clone();
        self.parties.remove(pos);
        self.add_log(format!(
            "【部隊解散】部隊『{party_name}』が解散されました。"
        ));
        Ok(())
    }

    /// 冒険者を部隊（パーティ）に配属する
    pub fn add_party_member(
        &mut self,
        party_id: u64,
        adventurer_id: u64,
    ) -> Result<(), &'static str> {
        // 冒険者の存在と状態チェック
        let adv_name = {
            let adv = self
                .adventurers
                .iter()
                .find(|a| a.id == adventurer_id)
                .ok_or("冒険者が見つかりません")?;
            if !adv.status.is_available() {
                return Err("待機中以外の冒険者は部隊に配属できません");
            }
            adv.name.clone()
        };

        // 既に他の部隊に所属していないか確認
        if let Some(existing_party) = self
            .parties
            .iter()
            .find(|p| p.member_ids.contains(&adventurer_id))
        {
            if existing_party.id == party_id {
                return Err("既にこの部隊に配属されています");
            }
            return Err("既に別の部隊に所属しています（まず現在の部隊から外してください）");
        }

        // 対象パーティの確認と追加
        let member_limit = self.party_member_limit();
        let party = self
            .parties
            .iter_mut()
            .find(|p| p.id == party_id)
            .ok_or("部隊が見つかりません")?;

        if party.member_ids.len() >= member_limit {
            return Err("部隊の最大人数に達しています");
        }
        party.add_member_with_limit(adventurer_id, member_limit)?;
        let party_name = party.name.clone();

        self.add_log(format!(
            "【部隊編成】{adv_name} が部隊『{party_name}』に配属されました。"
        ));
        Ok(())
    }

    /// 冒険者を部隊（パーティ）から除外する
    pub fn remove_party_member(
        &mut self,
        party_id: u64,
        adventurer_id: u64,
    ) -> Result<(), &'static str> {
        if self.is_party_on_quest(party_id) {
            return Err("出撃中の部隊からはメンバーを除外できません");
        }

        let adv_name = self
            .adventurers
            .iter()
            .find(|a| a.id == adventurer_id)
            .map_or_else(|| format!("ID:{adventurer_id}"), |a| a.name.clone());

        let party = self
            .parties
            .iter_mut()
            .find(|p| p.id == party_id)
            .ok_or("部隊が見つかりません")?;

        if !party.remove_member(adventurer_id) {
            return Err("冒険者はこの部隊に所属していません");
        }

        let party_name = party.name.clone();
        self.add_log(format!(
            "【部隊編成】{adv_name} が部隊『{party_name}』から外れました。"
        ));
        Ok(())
    }

    /// 冒険者が所属している部隊を取得
    pub fn get_adventurer_party(&self, adventurer_id: u64) -> Option<&Party> {
        self.parties
            .iter()
            .find(|p| p.member_ids.contains(&adventurer_id))
    }

    /// 部隊の代表者（先頭の冒険者）を取得
    pub fn get_party_leader(&self, party_id: u64) -> Option<&Adventurer> {
        let party = self.parties.iter().find(|p| p.id == party_id)?;
        let leader_id = party.leader_id()?;
        self.adventurers.iter().find(|a| a.id == leader_id)
    }

    /// 部隊が現在クエストに出撃中かどうか
    pub fn is_party_on_quest(&self, party_id: u64) -> bool {
        self.quests
            .iter()
            .any(|q| q.is_dispatched && q.assigned_party_id == Some(party_id))
    }

    /// クエスト完了報告をすべて消去（確認完了）
    pub fn clear_quest_reports(&mut self) {
        self.latest_quest_reports.clear();
    }

    /// パーティをクエストに派遣する（新設計）
    pub fn dispatch_quest_party(
        &mut self,
        quest_idx: usize,
        party_id: u64,
    ) -> Result<(), &'static str> {
        if quest_idx >= self.quests.len() {
            return Err("クエストが存在しません");
        }
        if self.quests[quest_idx].is_dispatched {
            return Err("このクエストは既に派遣中です");
        }
        let quest_id = self.quests[quest_idx].id;

        let party = self
            .parties
            .iter()
            .find(|p| p.id == party_id)
            .ok_or("パーティが存在しません")?;
        if party.member_ids.is_empty() {
            return Err("パーティにメンバーがいません");
        }

        // 全メンバーが待機可能か確認
        for &m_id in &party.member_ids {
            let adv = self
                .adventurers
                .iter()
                .find(|a| a.id == m_id)
                .ok_or("冒険者が見つかりません")?;
            if !adv.status.is_available() {
                return Err("パーティ内に派遣不可能な冒険者が含まれています");
            }
        }

        // 冒険者を派遣中状態に（配列インデックスではなく Quest.id を保持）
        for &m_id in &party.member_ids {
            if let Some(adv) = self.adventurers.iter_mut().find(|a| a.id == m_id) {
                adv.status = AdventurerStatus::OnQuest { quest_id };
            }
        }

        let party_name = party.name.clone();
        let (quest_title, days_required) = {
            let quest = &mut self.quests[quest_idx];
            quest.dispatch(party);
            (quest.title.clone(), quest.days_required)
        };

        self.add_log(format!(
            "【部隊派遣】部隊『{party_name}』が『{quest_title}』へ出撃しました（所要: {days_required}日）。"
        ));

        Ok(())
    }

    /// 旧UI・テスト互換ヘルパー: 単独冒険者を派遣する
    pub fn dispatch_quest(&mut self, quest_idx: usize, adventurer_name: &str) -> bool {
        let adv_id = match self
            .adventurers
            .iter()
            .find(|a| a.name == adventurer_name && a.status.is_available())
        {
            Some(a) => a.id,
            None => return false,
        };

        // この冒険者が所属するパーティを探すか、単独臨時パーティを即席編成
        let party_id =
            if let Some(existing) = self.parties.iter().find(|p| p.member_ids.contains(&adv_id)) {
                existing.id
            } else {
                let new_id = (self.parties.len() as u64) + 100;
                let mut p = Party::new(new_id, format!("{adventurer_name}隊"));
                let _ = p.add_member(adv_id);
                self.parties.push(p);
                new_id
            };

        self.dispatch_quest_party(quest_idx, party_id).is_ok()
    }

    /// 指定インデックスのアイテムを指定個数売却（現在市場相場倍率を反映）
    pub fn sell_item_quantity(&mut self, idx: usize, quantity: u32) -> Option<i64> {
        if idx >= self.inventory.len() {
            return None;
        }
        if self.inventory[idx].count == 0 {
            self.inventory.remove(idx);
            return None;
        }
        if quantity == 0 {
            return None;
        }

        let sell_count = quantity.min(self.inventory[idx].count);
        let item = &self.inventory[idx];
        let multiplier = self.market_multiplier(&item.category);
        let unit_price = item.effective_market_price(multiplier);
        let unit_profit = item.effective_unit_profit(multiplier);
        let sales_multiplier = self.appraiser_sales_multiplier();
        let revenue =
            ((unit_price as f64) * i64::from(sell_count) as f64 * sales_multiplier).round() as i64;
        let profit =
            ((unit_profit as f64) * i64::from(sell_count) as f64 * sales_multiplier).round() as i64;
        let item_name = item.name.clone();

        self.record_transaction(LedgerKind::SalesRevenue, revenue);

        self.inventory[idx].count -= sell_count;
        if self.inventory[idx].count == 0 {
            self.inventory.remove(idx);
        }

        self.add_log(format!(
            "【売却】『{item_name}』を{sell_count}個市場へ売却し、{revenue} G（相場 {}%、損益 {profit:+} G）を得ました。",
            (multiplier * 100.0).round() as i64,
        ));

        Some(revenue)
    }

    /// 指定インデックスのアイテムを1個売却（現在市場相場倍率を反映）
    pub fn sell_item(&mut self, idx: usize) -> Option<i64> {
        self.sell_item_quantity(idx, 1)
    }

    /// 指定インデックスのアイテム在庫をすべて売却（現在市場相場倍率を反映）
    pub fn sell_item_all(&mut self, idx: usize) -> Option<i64> {
        let count = self.inventory.get(idx)?.count;
        if count == 0 {
            self.inventory.remove(idx);
            return None;
        }
        self.sell_item_quantity(idx, count)
    }

    /// 全在庫を一括売却（現在市場相場倍率を反映）
    pub fn sell_all_items(&mut self) -> i64 {
        let valuation = self.inventory_valuation();
        let total_earn = (valuation.total_effective_value as f64
            * self.appraiser_sales_multiplier())
        .round() as i64;

        if total_earn > 0 {
            self.record_transaction(LedgerKind::SalesRevenue, total_earn);
            self.inventory.clear();
            self.add_log(format!(
                "【一括売却】全在庫を市場へ売却し、合計 {total_earn} G（見込損益 {:+} G）を得ました！",
                valuation.total_expected_profit
            ));
        }

        total_earn
    }

    /// ログを追加（最大50件保持）
    pub fn add_log(&mut self, message: impl Into<String>) {
        self.logs.push(message.into());
        if self.logs.len() > 50 {
            self.logs.remove(0);
        }
    }

    // ──────────────────────────────────────────────────────────────
    // クエスト自動補充
    // ──────────────────────────────────────────────────────────────

    /// 受注待ちクエストを補充する（上限8件、5日ごとに呼ばれる）
    fn refill_quests(&mut self) {
        let max_available = self.quest_board_limit();
        let available_count = self.quests.iter().filter(|q| !q.is_dispatched).count();
        if available_count >= max_available {
            return;
        }
        // 1〜2件補充
        let count_to_add = {
            let r: u32 = self.rng.gen_range(0..2);
            (r + 1) as usize
        };
        let actually_add = count_to_add.min(max_available - available_count);

        for _ in 0..actually_add {
            let new_id = self.alloc_entity_id();
            let quest = generate_quest(new_id, self.guild_rank, &mut self.rng);
            let title = quest.title.clone();
            self.quests.push(quest);
            self.unconfirmed_new_quests = self.unconfirmed_new_quests.saturating_add(1);
            self.add_log(format!(
                "【新規依頼】新しいクエスト『{title}』が掲示板に追加されました。"
            ));
        }
    }

    // ──────────────────────────────────────────────────────────────
    // 冒険者リクルートシステム
    // ──────────────────────────────────────────────────────────────

    /// 志願者を1名生成して pending_recruits に追加する（7日ごとに呼ばれる）
    fn maybe_generate_recruit(&mut self) {
        const MAX_PENDING: usize = 3;
        if self.pending_recruits.len() >= MAX_PENDING {
            return;
        }
        // 名声が高いほど志願者が来やすい（確率: 50% + 名声/4 ％）
        let prob: u32 = (50 + self.reputation / 4 + self.recruit_probability_bonus()).min(100);
        let roll: u32 = self.rng.gen_range(0..100);
        if roll >= prob {
            return;
        }

        let new_id = self.alloc_entity_id();
        let recruit = generate_recruit(new_id, self.reputation, &mut self.rng);
        let name = recruit.name.clone();
        let rank = recruit.rank.clone();
        self.pending_recruits.push(recruit);
        self.add_log(format!(
            "【志願者】{name}（{rank}ランク相当）がギルドへの入団を志願してきました！"
        ));
    }

    /// 志願者を採用する（pending_recruits → adventurers）
    pub fn accept_recruit(&mut self, idx: usize) -> Result<(), &'static str> {
        if idx >= self.pending_recruits.len() {
            return Err("志願者が見つかりません");
        }
        let recruit = self.pending_recruits.remove(idx);
        let name = recruit.name.clone();
        let rank = recruit.rank.clone();
        self.adventurers.push(recruit);
        self.add_log(format!(
            "【採用】{name}（{rank}ランク）をギルドメンバーとして採用しました！"
        ));
        Ok(())
    }

    /// 志願者を見送る（pending_recruits から除外するだけ）
    pub fn decline_recruit(&mut self, idx: usize) -> Result<(), &'static str> {
        if idx >= self.pending_recruits.len() {
            return Err("志願者が見つかりません");
        }
        let name = self.pending_recruits[idx].name.clone();
        self.pending_recruits.remove(idx);
        self.add_log(format!("【見送り】{name} の入団申請をお断りしました。"));
        Ok(())
    }

    // ──────────────────────────────────────────────────────────────
    // 冒険者引退・教官雇用フロー
    // ──────────────────────────────────────────────────────────────

    /// 冒険者を引退させる（待機中のみ可能）
    pub fn retire_adventurer(&mut self, adventurer_id: u64) -> Result<(), &'static str> {
        let adv = self
            .adventurers
            .iter_mut()
            .find(|a| a.id == adventurer_id)
            .ok_or("冒険者が見つかりません")?;

        if !matches!(adv.status, AdventurerStatus::Standby) {
            return Err("待機中の冒険者のみ引退できます");
        }

        let name = adv.name.clone();
        let age = adv.age;
        adv.status = AdventurerStatus::Retired;

        // 全部隊から除外
        for party in &mut self.parties {
            party.remove_member(adventurer_id);
        }

        self.add_log(format!(
            "【引退】{name}（{age}歳）が冒険者としての現役を引退しました。教官採用が可能です。"
        ));
        Ok(())
    }

    /// 引退済み冒険者を訓練所教官として雇用する
    pub fn hire_as_instructor(
        &mut self,
        adventurer_id: u64,
        daily_salary: i64,
    ) -> Result<(), &'static str> {
        let adv = self
            .adventurers
            .iter()
            .find(|a| a.id == adventurer_id)
            .ok_or("冒険者が見つかりません")?;

        if !matches!(adv.status, AdventurerStatus::Retired) {
            return Err("引退済みの冒険者のみ教官として雇用できます");
        }

        // 既に教官として雇用済みかチェック
        if self
            .training_dojo
            .instructors
            .iter()
            .any(|i| i.adventurer_id == Some(adventurer_id))
        {
            return Err("この冒険者は既に教官として雇用されています");
        }

        let instructor = super::training::Instructor::from_retired_adventurer(adv, daily_salary);
        let inst_name = instructor.name.clone();
        let skill_name = instructor.specialty_skill.name();
        self.training_dojo.add_instructor(instructor);

        self.add_log(format!(
            "【教官就任】{inst_name} が訓練所の指導員として就任しました。得意分野：{skill_name}（日給: {daily_salary}G）"
        ));
        Ok(())
    }

    /// 教官を解雇する
    pub fn dismiss_instructor(&mut self, adventurer_id: u64) -> Result<(), &'static str> {
        let pos = self
            .training_dojo
            .instructors
            .iter()
            .position(|i| i.adventurer_id == Some(adventurer_id))
            .ok_or("該当する教官が見つかりません")?;

        let name = self.training_dojo.instructors[pos].name.clone();
        self.training_dojo.instructors.remove(pos);
        self.add_log(format!("【教官解雇】{name} が訓練所の教官職を退きました。"));
        Ok(())
    }

    /// 冒険者を訓練生として道場に登録する
    pub fn enroll_trainee(&mut self, adventurer_id: u64) -> Result<(), &'static str> {
        let adv = self
            .adventurers
            .iter_mut()
            .find(|a| a.id == adventurer_id)
            .ok_or("冒険者が見つかりません")?;

        if !matches!(adv.status, AdventurerStatus::Standby) {
            return Err("待機中の冒険者のみ訓練所に登録できます");
        }

        self.training_dojo.enroll_trainee(adventurer_id)?;
        adv.status = AdventurerStatus::Training;
        let name = adv.name.clone();

        // 所属部隊があれば除外
        for party in &mut self.parties {
            party.remove_member(adventurer_id);
        }

        self.add_log(format!(
            "【道場入門】{name} が訓練所の訓練生として入門しました。"
        ));
        Ok(())
    }

    /// 冒険者を訓練所から退所（卒業）させる
    pub fn remove_trainee(&mut self, adventurer_id: u64) -> Result<(), &'static str> {
        let adv = self
            .adventurers
            .iter_mut()
            .find(|a| a.id == adventurer_id)
            .ok_or("冒険者が見つかりません")?;

        if !self.training_dojo.remove_trainee(adventurer_id) {
            return Err("この冒険者は訓練生として登録されていません");
        }

        if matches!(adv.status, AdventurerStatus::Training) {
            adv.status = AdventurerStatus::Standby;
        }

        let name = adv.name.clone();
        self.add_log(format!(
            "【道場卒業】{name} が訓練所での修練を修了・退所しました。"
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_transaction_updates_balance_totals_and_ledger() {
        let mut state = GameState::new_default();
        let initial_gold = state.gold;

        state.record_transaction(LedgerKind::Commission, 10);
        state.record_transaction(LedgerKind::SalesRevenue, 20);
        state.record_transaction(LedgerKind::Tribute, 30);
        state.record_transaction(LedgerKind::DailyExpense, 40);

        assert_eq!(state.gold, initial_gold - 40);
        assert_eq!(state.total_commission, 10);
        assert_eq!(state.total_sales_revenue, 20);
        assert_eq!(state.total_expenses, 70);
        assert_eq!(state.ledger.len(), 4);
        assert_eq!(
            state
                .ledger
                .iter()
                .map(|entry| entry.kind)
                .collect::<Vec<_>>(),
            vec![
                LedgerKind::Commission,
                LedgerKind::SalesRevenue,
                LedgerKind::Tribute,
                LedgerKind::DailyExpense,
            ]
        );
    }
}
