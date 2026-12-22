use rand::Rng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

/// 冒険者の基礎能力値
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stats {
    pub hp: u32,
    pub max_hp: u32,
    pub strength: u32,     // 物理攻撃力・運搬力
    pub defense: u32,      // 物理耐久力
    pub intelligence: u32, // 魔法力・知識・鑑定
    pub agility: u32,      // 行動力・回避・逃走
    pub dexterity: u32,    // 命中率・罠解除・採取
    pub leadership: u32,   // 統率力（パーティ連携値向上・混乱防止）
}

impl Stats {
    pub const fn new(
        max_hp: u32,
        strength: u32,
        defense: u32,
        intelligence: u32,
        agility: u32,
        dexterity: u32,
        leadership: u32,
    ) -> Self {
        Self {
            hp: max_hp,
            max_hp,
            strength,
            defense,
            intelligence,
            agility,
            dexterity,
            leadership,
        }
    }

    /// 加齢による身体能力の減衰（知力・統率は減りにくい）
    pub fn apply_aging_decay(&mut self) {
        if self.max_hp > 10 {
            self.max_hp = (self.max_hp.saturating_sub(1)).max(10);
            self.hp = self.hp.min(self.max_hp);
        }
        if self.strength > 3 {
            self.strength = self.strength.saturating_sub(1);
        }
        if self.agility > 3 {
            self.agility = self.agility.saturating_sub(1);
        }
        if self.defense > 3 {
            self.defense = self.defense.saturating_sub(1);
        }
    }
}

/// スキルの種類（職業制を廃止し、スキル制を採用）
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SkillType {
    // 物理戦闘系
    Swordsmanship, // 剣術
    Shieldwork,    // 盾術（味方保護・被ダメ軽減）
    Archery,       // 弓術（遠隔・先制攻撃）
    MartialArts,   // 体術

    // 魔法・神秘系
    AttackMagic,  // 攻撃魔法（高火力殲滅）
    HealingMagic, // 治癒魔法（負傷治療・戦死回避）
    SupportMagic, // 支援魔法（バフ・防御障壁）

    // 探索・技術系
    Scouting,   // 斥候（索敵・危険察知）
    DisarmTrap, // 罠解除・解錠
    Herbalism,  // 薬草採取（採取収量UP）
    Mining,     // 鉱石採掘

    // 指導・統率系
    Tactics,     // 戦術指揮（大部隊の統率）
    Cooperation, // 連携補佐（連携値上昇ボーナス）
    Mentorship,  // 指導術（教官時の成長率ボーナス）
}

impl SkillType {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Swordsmanship => "剣術",
            Self::Shieldwork => "盾術",
            Self::Archery => "弓術",
            Self::MartialArts => "体術",
            Self::AttackMagic => "攻撃魔法",
            Self::HealingMagic => "治癒魔法",
            Self::SupportMagic => "支援魔法",
            Self::Scouting => "斥候術",
            Self::DisarmTrap => "罠解除",
            Self::Herbalism => "薬草採取",
            Self::Mining => "鉱石採掘",
            Self::Tactics => "戦術指揮",
            Self::Cooperation => "連携協調",
            Self::Mentorship => "指導術",
        }
    }
}

/// 習得しているスキル
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Skill {
    pub skill_type: SkillType,
    pub level: u32,
    pub exp: u32,
}

impl Skill {
    pub const fn new(skill_type: SkillType, level: u32) -> Self {
        Self {
            skill_type,
            level,
            exp: 0,
        }
    }

    #[must_use]
    pub const fn exp_for_next_level(&self) -> u32 {
        if self.level >= 10 {
            0
        } else {
            self.level * 100
        }
    }

    /// 経験値加算とレベルアップ判定（Lv10上限）
    pub const fn add_exp(&mut self, amount: u32) -> bool {
        if self.level >= 10 {
            return false;
        }
        self.exp += amount;
        let required = self.level * 100;
        if self.exp >= required {
            self.exp -= required;
            self.level += 1;
            true
        } else {
            false
        }
    }
}

/// 死因
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DeathCause {
    KilledInAction(String), // クエスト名等の戦死
    NaturalDeath,           // 老衰
}

/// 冒険者の状態
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AdventurerStatus {
    Standby,                                // 待機中
    OnQuest { quest_id: u64 },              // クエスト派遣中（Quest.idを参照）
    Training,                               // 訓練所で指導・特訓中
    Injured { days_remaining: u32 },        // 負傷療養中
    Retired,                                // 現役引退（教官雇用可能）
    Fallen { cause: DeathCause, day: u32 }, // 死亡・永眠
}

impl AdventurerStatus {
    pub const fn is_available(&self) -> bool {
        matches!(self, Self::Standby)
    }

    pub fn display_name(&self) -> String {
        match self {
            Self::Standby => "待機中".to_string(),
            Self::OnQuest { .. } => "派遣中".to_string(),
            Self::Training => "訓練中".to_string(),
            Self::Injured { days_remaining } => format!("療養中（残{days_remaining}日）"),
            Self::Retired => "引退".to_string(),
            Self::Fallen { cause, day } => match cause {
                DeathCause::KilledInAction(q) => format!("殉職 ({day}日目: {q})"),
                DeathCause::NaturalDeath => format!("永眠 ({day}日目: 老衰)"),
            },
        }
    }
}

/// 冒険者エンティティ
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Adventurer {
    pub id: u64,
    pub name: String,
    pub rank: String,             // F, E, D, C, B, A, S
    pub age: u32,                 // 年齢
    pub natural_lifespan: u32,    // 寿命（70〜85歳など）
    pub stats: Stats,             // 基礎能力値
    pub skills: Vec<Skill>,       // 習得スキル一覧
    pub status: AdventurerStatus, // 現在の状態
    pub completed_quests: u32,    // クエスト完了数
}

/// 指定シードと地域に応じて開業直後の冒険者を動的生成する。
pub fn generate_initial_adventurers<R: Rng>(location: &str, rng: &mut R) -> Vec<Adventurer> {
    const NAME_POOL: &[&str] = &[
        "アレン",
        "エレナ",
        "ボリス",
        "リナ",
        "クルト",
        "セラ",
        "ノア",
        "ガルド",
    ];
    const SKILL_POOL: &[SkillType] = &[
        SkillType::Swordsmanship,
        SkillType::Shieldwork,
        SkillType::Archery,
        SkillType::AttackMagic,
        SkillType::HealingMagic,
        SkillType::Scouting,
        SkillType::DisarmTrap,
        SkillType::Herbalism,
        SkillType::Mining,
        SkillType::Tactics,
    ];

    let mut names: Vec<&str> = NAME_POOL.to_vec();
    names.shuffle(rng);
    let location_skill = match location {
        "港町" | "交易都市" => SkillType::Tactics,
        "辺境の砦" => SkillType::Swordsmanship,
        "学術都市" => SkillType::AttackMagic,
        _ => SkillType::Cooperation,
    };

    (0..5)
        .map(|index| {
            let id = u64::try_from(index + 1).unwrap_or(1);
            let skill_count = rng.gen_range(1..=3);
            let mut skills = Vec::new();
            for skill_index in 0..skill_count {
                let skill = if index == 0 && skill_index == 0 {
                    location_skill
                } else {
                    SKILL_POOL[rng.gen_range(0..SKILL_POOL.len())]
                };
                if !skills
                    .iter()
                    .any(|known_skill: &Skill| known_skill.skill_type == skill)
                {
                    skills.push(Skill::new(skill, rng.gen_range(1..=3)));
                }
            }
            Adventurer::new(
                id,
                names[index],
                if rng.gen_bool(0.35) { "C" } else { "D" },
                rng.gen_range(20..=32),
                rng.gen_range(72..=84),
                Stats::new(
                    rng.gen_range(70..=130),
                    rng.gen_range(8..=24),
                    rng.gen_range(8..=22),
                    rng.gen_range(8..=24),
                    rng.gen_range(8..=22),
                    rng.gen_range(8..=22),
                    rng.gen_range(5..=18),
                ),
                skills,
            )
        })
        .collect()
}

impl Adventurer {
    pub fn new(
        id: u64,
        name: impl Into<String>,
        rank: impl Into<String>,
        age: u32,
        natural_lifespan: u32,
        stats: Stats,
        skills: Vec<Skill>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            rank: rank.into(),
            age,
            natural_lifespan,
            stats,
            skills,
            status: AdventurerStatus::Standby,
            completed_quests: 0,
        }
    }

    /// 指定スキルのレベルを取得（未習得なら0）
    pub fn skill_level(&self, skill_type: SkillType) -> u32 {
        self.skills
            .iter()
            .find(|s| s.skill_type == skill_type)
            .map_or(0, |s| s.level)
    }

    /// スキル経験値を獲得（なければLv1として新規習得）
    pub fn gain_skill_exp(&mut self, skill_type: SkillType, amount: u32) -> bool {
        if let Some(skill) = self.skills.iter_mut().find(|s| s.skill_type == skill_type) {
            skill.add_exp(amount)
        } else {
            let mut skill = Skill::new(skill_type, 1);
            let leveled = skill.add_exp(amount);
            self.skills.push(skill);
            leveled
        }
    }

    /// クエスト完度・スキル・戦闘力に基づく個人ランク昇格判定
    pub fn update_rank_by_progress(&mut self) -> Option<(String, String)> {
        let old_rank = self.rank.clone();
        let max_skill_level = self
            .skills
            .iter()
            .map(|skill| skill.level)
            .max()
            .unwrap_or(0);
        let combat_power = self.total_combat_power();

        let next_rank =
            if self.completed_quests >= 35 && combat_power >= 850 && max_skill_level >= 8 {
                "S"
            } else if self.completed_quests >= 20 && combat_power >= 650 && max_skill_level >= 7 {
                "A"
            } else if self.completed_quests >= 10 && combat_power >= 450 && max_skill_level >= 6 {
                "B"
            } else if self.completed_quests >= 5 && combat_power >= 300 && max_skill_level >= 4 {
                "C"
            } else if self.completed_quests >= 2 && combat_power >= 180 && max_skill_level >= 3 {
                "D"
            } else {
                "E"
            };

        let rank_weight = |rank: &str| match rank {
            "S" => 5,
            "A" => 4,
            "B" => 3,
            "C" => 2,
            "D" => 1,
            _ => 0,
        };

        if rank_weight(next_rank) > rank_weight(&self.rank) {
            self.rank = next_rank.to_string();
            Some((old_rank, next_rank.to_string()))
        } else {
            None
        }
    }

    /// 最高レベルのスキル等から通称・代表ロールを動的に生成
    pub fn primary_role(&self) -> String {
        let Some(best_skill) = self.skills.iter().max_by_key(|s| s.level) else {
            return "新人冒険者".to_string();
        };
        match best_skill.skill_type {
            SkillType::Swordsmanship => format!("剣士 (Lv{})", best_skill.level),
            SkillType::Shieldwork => format!("重装衛士 (Lv{})", best_skill.level),
            SkillType::Archery => format!("射手 (Lv{})", best_skill.level),
            SkillType::MartialArts => format!("武闘家 (Lv{})", best_skill.level),
            SkillType::AttackMagic => format!("魔導士 (Lv{})", best_skill.level),
            SkillType::HealingMagic => format!("治癒術士 (Lv{})", best_skill.level),
            SkillType::SupportMagic => format!("付与魔導士 (Lv{})", best_skill.level),
            SkillType::Scouting => format!("斥候 (Lv{})", best_skill.level),
            SkillType::DisarmTrap => format!("盗賊・工作員 (Lv{})", best_skill.level),
            SkillType::Herbalism => format!("薬草採取師 (Lv{})", best_skill.level),
            SkillType::Mining => format!("探鉱士 (Lv{})", best_skill.level),
            SkillType::Tactics => format!("指揮官 (Lv{})", best_skill.level),
            SkillType::Cooperation => format!("遊撃支援士 (Lv{})", best_skill.level),
            SkillType::Mentorship => format!("指導員 (Lv{})", best_skill.level),
        }
    }

    /// UI表示用の総合戦闘力・実力目安
    pub fn total_combat_power(&self) -> u32 {
        let stats_sum = self.stats.hp / 2
            + self.stats.strength
            + self.stats.defense
            + self.stats.intelligence
            + self.stats.agility;
        let skill_bonus: u32 = self.skills.iter().map(|s| s.level * 10).sum();
        stats_sum + skill_bonus
    }

    /// 1年経過による加齢処理（老衰判定は呼び出し側で行う）
    pub fn age_one_year(&mut self) {
        self.age += 1;
        // 45歳を超えると身体能力が徐々に衰退
        if self.age >= 45 {
            self.stats.apply_aging_decay();
        }
    }
}

// ──────────────────────────────────────────────────────────────
// 志願者（リクルート）ランダム生成
// ──────────────────────────────────────────────────────────────

/// ギルドランクと名声に基づいて志願者を1名ランダム生成する
pub fn generate_recruit<R: Rng>(id: u64, reputation: u32, rng: &mut R) -> Adventurer {
    let (rank, stat_base, skill_max_lv) = recruit_quality_tier(reputation, rng);

    let name = pick_name(rng);
    let age: u32 = rng.gen_range(16..=30);
    let lifespan: u32 = rng.gen_range(70..=85);

    // 能力値（ランク帯によってベースが変わる）
    let hp = stat_base + rng.gen_range(0..30);
    let str_ = stat_base / 4 + rng.gen_range(0..8);
    let def_ = stat_base / 5 + rng.gen_range(0..6);
    let int_ = stat_base / 5 + rng.gen_range(0..6);
    let agi = stat_base / 5 + rng.gen_range(0..6);
    let dex = stat_base / 5 + rng.gen_range(0..6);
    let ldr = rng.gen_range(5..=15);
    let stats = Stats::new(hp, str_, def_, int_, agi, dex, ldr);

    // スキル（1〜3種、各1〜skill_max_lv）
    let all_skills = ALL_SKILL_TYPES;
    let num_skills = rng.gen_range(1..=3usize).min(all_skills.len());
    let mut chosen_skills: Vec<SkillType> = Vec::new();
    while chosen_skills.len() < num_skills {
        let s = all_skills[rng.gen_range(0..all_skills.len())];
        if !chosen_skills.contains(&s) {
            chosen_skills.push(s);
        }
    }
    let skills = chosen_skills
        .into_iter()
        .map(|st| Skill::new(st, rng.gen_range(1..=skill_max_lv)))
        .collect();

    Adventurer::new(id, name, rank, age, lifespan, stats, skills)
}

/// 名声に応じた志願者の品質ティアを決定する
/// 戻り値: (ランク文字列, HPベース値, スキル最大Lv)
fn recruit_quality_tier<R: Rng>(reputation: u32, rng: &mut R) -> (&'static str, u32, u32) {
    // 名声が高いほど高ランク志願者の出現率が上がる
    let high_roll = reputation / 20; // 0〜5+ の重み加算
    let roll = rng.gen_range(0..100u32);

    if roll + high_roll >= 95 {
        ("A", 180, 6)
    } else if roll + high_roll >= 85 {
        ("B", 150, 5)
    } else if roll + high_roll >= 70 {
        ("C", 120, 4)
    } else if roll + high_roll >= 45 {
        ("D", 90, 3)
    } else {
        ("E", 65, 2)
    }
}

static ALL_SKILL_TYPES: &[SkillType] = &[
    SkillType::Swordsmanship,
    SkillType::Shieldwork,
    SkillType::Archery,
    SkillType::MartialArts,
    SkillType::AttackMagic,
    SkillType::HealingMagic,
    SkillType::SupportMagic,
    SkillType::Scouting,
    SkillType::DisarmTrap,
    SkillType::Herbalism,
    SkillType::Mining,
    SkillType::Tactics,
    SkillType::Cooperation,
];

/// ランダムな日本風名前を返す（男女混合）
fn pick_name<R: Rng>(rng: &mut R) -> String {
    static NAMES: &[&str] = &[
        "レオン",
        "ミア",
        "カイン",
        "シェリー",
        "ドラン",
        "フィア",
        "ゼノン",
        "ルーシー",
        "ガルド",
        "ティア",
        "ライル",
        "エルザ",
        "バルト",
        "ニア",
        "クロイス",
        "マリア",
        "ジン",
        "フランカ",
        "ヴァルク",
        "アイリ",
        "ソラン",
        "レナ",
        "グレン",
        "ユナ",
        "トール",
        "エスタ",
        "アイク",
        "ラナ",
        "ライガン",
        "セナ",
        "デュラン",
        "アリシア",
        "ベルク",
        "タリア",
        "レヴィン",
        "コーネリア",
    ];
    NAMES[rng.gen_range(0..NAMES.len())].to_string()
}
