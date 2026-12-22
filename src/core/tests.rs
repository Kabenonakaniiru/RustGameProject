use super::*;

fn deserialize_legacy_save(
    state: &GameState,
    update_json: impl FnOnce(&mut serde_json::Value),
) -> GameState {
    let mut value = serde_json::to_value(state).expect("Should serialize");
    update_json(&mut value);
    let legacy_json = serde_json::to_string(&value).expect("Should re-serialize");
    serde_json::from_str(&legacy_json).expect("Should deserialize legacy save")
}

mod audit_finance;
mod inventory;
mod party;
mod quest;
mod state;
mod training;
