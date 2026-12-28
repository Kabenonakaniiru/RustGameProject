use super::adventurer::Adventurer;
use serde::{Deserialize, Serialize};

/// ギルドの殿堂（歴代の功労者・追悼録）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HallOfFameAdventurer {
    pub adventurer_id: u64,
    pub name: String,
    pub final_rank: String,
    pub age: u32,
    pub completed_quests: u32,
    pub primary_role: String,
    pub reason: String, // "老衰永眠", "戦死 (○○クエスト)", "名誉引退"
    pub recorded_day: u32,
}

impl HallOfFameAdventurer {
    pub fn from_adventurer(adv: &Adventurer, reason: impl Into<String>, day: u32) -> Self {
        Self {
            adventurer_id: adv.id,
            name: adv.name.clone(),
            final_rank: adv.rank.clone(),
            age: adv.age,
            completed_quests: adv.completed_quests,
            primary_role: adv.primary_role(),
            reason: reason.into(),
            recorded_day: day,
        }
    }
}

/// 周回引継ぎ・全周回共有メタデータ
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct MetaState {
    #[serde(default)]
    pub playthrough_count: u32,
    #[serde(default)]
    pub highest_guild_rank: String,
    #[serde(default)]
    pub hall_of_fame: Vec<HallOfFameAdventurer>,
    #[serde(default)]
    pub unlocked_blueprints: Vec<String>, // アンロックされた道場秘伝や施設
    #[serde(default)]
    pub finalized_run_seeds: Vec<u64>,
}

impl MetaState {
    pub fn new() -> Self {
        Self {
            playthrough_count: 1,
            highest_guild_rank: "F".to_string(),
            hall_of_fame: Vec::new(),
            unlocked_blueprints: Vec::new(),
            finalized_run_seeds: Vec::new(),
        }
    }

    /// 殿堂への登録
    pub fn record_adventurer(&mut self, entry: HallOfFameAdventurer) {
        if !self.hall_of_fame.iter().any(|existing| {
            existing.adventurer_id == entry.adventurer_id
                && existing.recorded_day == entry.recorded_day
                && existing.reason == entry.reason
        }) {
            self.hall_of_fame.push(entry);
        }
    }

    pub fn record_highest_rank(&mut self, rank: &str) {
        if guild_rank_value(rank) > guild_rank_value(&self.highest_guild_rank) {
            self.highest_guild_rank = rank.to_string();
        }
    }

    pub fn unlock_blueprint(&mut self, blueprint: impl Into<String>) {
        let blueprint = blueprint.into();
        if !self.unlocked_blueprints.contains(&blueprint) {
            self.unlocked_blueprints.push(blueprint);
        }
    }

    pub fn record_playthrough_end(&mut self, run_seed: u64) {
        if !self.finalized_run_seeds.contains(&run_seed) {
            self.finalized_run_seeds.push(run_seed);
            self.playthrough_count = self.playthrough_count.saturating_add(1);
        }
    }
}

const fn guild_rank_value(rank: &str) -> u32 {
    match rank.as_bytes() {
        [b'S'] => 6,
        [b'A'] => 5,
        [b'B'] => 4,
        [b'C'] => 3,
        [b'D'] => 2,
        [b'E'] => 1,
        _ => 0,
    }
}
