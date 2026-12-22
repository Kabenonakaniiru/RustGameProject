pub mod adventurer;
pub mod audit;
pub mod finance;
pub mod guild_rank;
pub mod inventory;
pub mod meta;
pub mod party;
pub mod quest;
pub mod quest_loot;
pub mod state;
pub mod training;

pub use adventurer::{Adventurer, AdventurerStatus, DeathCause, Skill, SkillType, Stats};
pub use audit::{
    AUDIT_PERIOD_DAYS, AuditReport, AuditResult, MAX_CONSECUTIVE_FAILURES, MonthlyAudit,
};
pub use finance::{Staff, StaffRole, generate_staff_candidates};
pub use guild_rank::{
    FactionTrustRequirement, FactionTrustStatus, GuildRank, PromotionRequirement,
};
pub use inventory::{InventoryItem, InventoryValuation, MarketTrend};
pub use meta::{HallOfFameAdventurer, MetaState};
pub use party::{MAX_PARTY_MEMBERS, Party};
pub use quest::{
    ClientFaction, Quest, QuestDifficulty, QuestOutcomeType, QuestReport, QuestResolution,
};
pub use state::{FacilityLevels, FacilityType, GameState, LocationProfile};
pub use training::{Instructor, TrainingDojo};

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// セーブスロットの定数
pub const SAVE_SLOT_COUNT: usize = 5;
pub const SAVE_DIR: &str = "saves";

/// セーブスロットのサマリー情報（タイトル画面での一覧表示用）
#[derive(Debug, Clone)]
pub struct SaveSlotInfo {
    pub slot: usize,       // スロット番号 (1〜5)
    pub file_path: String, // ファイルパス
    pub guild_name: String,
    pub master_name: String,
    pub location: String,
    pub day: u32,
    pub guild_rank: String,
    pub status: SaveSlotStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveSlotStatus {
    Empty,
    Valid,
    Corrupted,
}

/// 指定ディレクトリ内のスロットファイルパスを返す
#[must_use]
pub fn slot_file_path_in_dir(dir: impl AsRef<Path>, slot: usize) -> std::path::PathBuf {
    dir.as_ref().join(format!("slot{slot:02}.json"))
}

/// 指定スロット番号のセーブファイルパスを返す
#[must_use]
pub fn slot_file_path(slot: usize) -> String {
    format!("{SAVE_DIR}/slot{slot:02}.json")
}

/// 全スロットのセーブ情報一覧を返す（空スロットは除外）
#[must_use]
pub fn list_save_slots() -> Vec<SaveSlotInfo> {
    let mut slots = Vec::new();
    for slot in 1..=SAVE_SLOT_COUNT {
        let path = slot_file_path(slot);
        if !Path::new(&path).exists() {
            continue;
        }
        match load_game(&path) {
            Ok(state) => slots.push(SaveSlotInfo {
                slot,
                file_path: path,
                guild_name: state.guild_name.clone(),
                master_name: state.master_name.clone(),
                location: state.location.clone(),
                day: state.day,
                guild_rank: format!("{:?}", state.guild_rank),
                status: SaveSlotStatus::Valid,
            }),
            Err(_) => slots.push(SaveSlotInfo {
                slot,
                file_path: path,
                guild_name: "不明".to_string(),
                master_name: "不明".to_string(),
                location: "不明".to_string(),
                day: 0,
                guild_rank: "不明".to_string(),
                status: SaveSlotStatus::Corrupted,
            }),
        }
    }
    slots
}

/// ゲーム状態を指定ディレクトリ内の指定スロット番号に JSON として保存
pub fn save_game_to_slot_in_dir(
    state: &GameState,
    slot: usize,
    dir: impl AsRef<Path>,
) -> Result<(), std::io::Error> {
    let dir = dir.as_ref();
    std::fs::create_dir_all(dir)?;
    let path = slot_file_path_in_dir(dir, slot);
    save_game(state, &path)
}

/// ゲーム状態を指定スロット番号に JSON として保存
pub fn save_game_to_slot(state: &GameState, slot: usize) -> Result<(), std::io::Error> {
    save_game_to_slot_in_dir(state, slot, SAVE_DIR)
}

/// 指定スロット番号から JSON を読み込み
pub fn load_game_from_slot(slot: usize) -> Result<GameState, std::io::Error> {
    let path = slot_file_path(slot);
    load_game(&path)
}

/// 指定スロットのセーブファイルを削除
pub fn delete_save_slot(slot: usize) -> Result<(), std::io::Error> {
    let path = slot_file_path(slot);
    if Path::new(&path).exists() {
        std::fs::remove_file(&path)?;
    }
    Ok(())
}

/// ゲーム状態を指定パスに JSON として保存
pub fn save_game(state: &GameState, path: impl AsRef<Path>) -> Result<(), std::io::Error> {
    let path = path.as_ref();
    let json = serde_json::to_vec_pretty(state).map_err(std::io::Error::other)?;
    let temp_path = path.with_extension(format!(
        "{}.tmp",
        path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("json")
    ));
    std::fs::write(&temp_path, json)?;
    let temp_file = File::open(&temp_path)?;
    temp_file.sync_all()?;
    std::fs::rename(&temp_path, path)?;
    Ok(())
}

/// 指定パスの JSON からゲーム状態を読み込み
pub fn load_game(path: impl AsRef<Path>) -> Result<GameState, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let state = serde_json::from_reader(reader).map_err(std::io::Error::other)?;
    Ok(state)
}

#[cfg(test)]
mod tests;
