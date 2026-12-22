use super::adventurer::SkillType;
use super::inventory::InventoryItem;
use super::quest::{ClientFaction, QuestDifficulty, QuestOutcomeType};
use rand::Rng;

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
