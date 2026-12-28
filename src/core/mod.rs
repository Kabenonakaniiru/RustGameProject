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
pub use state::{FacilityLevels, FacilityType, GameState, GameStateSnapshot, LocationProfile};
pub use training::{Instructor, TrainingDojo};

use std::fs::File;
use std::io::{BufReader, Write};
use std::path::Path;

/// セーブスロットの定数
pub const SAVE_SLOT_COUNT: usize = 5;
pub const SAVE_DIR: &str = "saves";
pub const META_FILE_PATH: &str = "saves/meta.json";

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
    list_save_slots_in_dir(SAVE_DIR)
}

/// 指定ディレクトリ内のスロット一覧を返す
#[must_use]
pub fn list_save_slots_in_dir(dir: impl AsRef<Path>) -> Vec<SaveSlotInfo> {
    let mut slots = Vec::new();
    for slot in 1..=SAVE_SLOT_COUNT {
        let path = slot_file_path_in_dir(&dir, slot);
        if !Path::new(&path).exists() {
            continue;
        }
        let file_path = path.to_string_lossy().into_owned();
        match load_game(&path) {
            Ok(state) => slots.push(SaveSlotInfo {
                slot,
                file_path,
                guild_name: state.guild_name.clone(),
                master_name: state.master_name.clone(),
                location: state.location.clone(),
                day: state.day,
                guild_rank: format!("{:?}", state.guild_rank),
                status: SaveSlotStatus::Valid,
            }),
            Err(_) => slots.push(SaveSlotInfo {
                slot,
                file_path,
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
    delete_save_slot_in_dir(slot, SAVE_DIR)
}

/// 指定ディレクトリ内のスロットファイルを削除
pub fn delete_save_slot_in_dir(slot: usize, dir: impl AsRef<Path>) -> Result<(), std::io::Error> {
    let path = slot_file_path_in_dir(dir, slot);
    if Path::new(&path).exists() {
        std::fs::remove_file(&path)?;
    }
    Ok(())
}

/// ゲーム状態を指定パスに JSON として保存
pub fn save_game(state: &GameState, path: impl AsRef<Path>) -> Result<(), std::io::Error> {
    let path = path.as_ref();
    let json = serde_json::to_vec_pretty(state).map_err(std::io::Error::other)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("save.json");

    let temp_path = loop {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let candidate = parent.join(format!(".{file_name}.tmp-{nonce}"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let write_result = file.write_all(&json).and_then(|()| file.sync_all());
                drop(file);
                if let Err(error) = write_result {
                    let _ = std::fs::remove_file(&candidate);
                    return Err(error);
                }
                break candidate;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };

    let replace_result = replace_save_file(&temp_path, path);
    if let Err(error) = replace_result {
        let _ = std::fs::remove_file(&temp_path);
        return Err(error);
    }

    #[cfg(unix)]
    if let Ok(dir) = File::open(parent) {
        let _ = dir.sync_all();
    }
    Ok(())
}

fn replace_save_file(temp_path: &Path, target_path: &Path) -> Result<(), std::io::Error> {
    replace_save_file_with(temp_path, target_path, |from, to| std::fs::rename(from, to))
}

fn replace_save_file_with(
    temp_path: &Path,
    target_path: &Path,
    replace: impl FnOnce(&Path, &Path) -> Result<(), std::io::Error>,
) -> Result<(), std::io::Error> {
    if !target_path.exists() {
        return replace(temp_path, target_path);
    }

    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let backup_path = target_path.with_extension(format!(
        "{}.bak-{nonce}",
        target_path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("json")
    ));

    std::fs::rename(target_path, &backup_path)?;
    if let Err(replace_error) = replace(temp_path, target_path) {
        if let Err(rollback_error) = std::fs::rename(&backup_path, target_path) {
            return Err(std::io::Error::other(format!(
                "{replace_error}; existing save rollback failed: {rollback_error}"
            )));
        }
        return Err(replace_error);
    }

    let _ = std::fs::remove_file(&backup_path);
    Ok(())
}

/// 指定パスの JSON からゲーム状態を読み込み
pub fn load_game(path: impl AsRef<Path>) -> Result<GameState, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let state = serde_json::from_reader(reader).map_err(std::io::Error::other)?;
    Ok(state)
}

/// 周回共有メタデータを指定パスへ保存する。
pub fn save_meta(meta: &MetaState, path: impl AsRef<Path>) -> Result<(), std::io::Error> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    save_game_json(meta, path)
}

/// 周回共有メタデータを指定パスから読み込む。
pub fn load_meta(path: impl AsRef<Path>) -> Result<MetaState, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    serde_json::from_reader(reader).map_err(std::io::Error::other)
}

fn save_game_json<T: serde::Serialize>(value: &T, path: &Path) -> Result<(), std::io::Error> {
    let json = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    save_bytes_atomically(&json, path)
}

fn save_bytes_atomically(json: &[u8], path: &Path) -> Result<(), std::io::Error> {
    let parent = path
        .parent()
        .filter(|value| !value.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("save.json");
    let temp_path = loop {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let candidate = parent.join(format!(".{file_name}.tmp-{nonce}"));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let write_result = file.write_all(json).and_then(|()| file.sync_all());
                drop(file);
                if let Err(error) = write_result {
                    let _ = std::fs::remove_file(candidate);
                    return Err(error);
                }
                break candidate;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    replace_save_file(&temp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests;
