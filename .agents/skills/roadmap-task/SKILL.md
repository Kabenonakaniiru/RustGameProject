---
name: roadmap-task
description: >-
  Guides single-task implementation from docs/ROADMAP.md in this Rust/egui guild simulation project.
  Use when asked to work on the next roadmap task, continue planned implementation, or run the standard implement-verify-document cycle.
---

# Roadmap Task Workflow

Execute **1 task per session** from `docs/ROADMAP.md` with minimal context overhead.

## 1. Select & Scope
- Run `./.agents/skills/roadmap-task/scripts/next-task.sh` to print the topmost unchecked task block from [docs/ROADMAP.md](../../../docs/ROADMAP.md), unless the user specifies another ID.

## 2. Implementation Guardrails
- **Test Baseline**: Keep `GameState::new_default()` deterministic with its fixed starter roster; put dynamic generation in `new_with_profile()`.
- **Save Compatibility**: Add `#[serde(default)]` (or `#[serde(default = "...")]`) to any new persisted fields and add a legacy JSON deserialization test in `src/core/mod.rs`.
- **UI Action Pattern**: Keep `src/core/` GUI-free. In `src/ui/views/`, render with `&GameState` returning `Vec<*Action>` and apply mutations afterwards (see `src/ui/views/market.rs` or `src/ui/views/training.rs`).
- **Lints**: Respect `Cargo.toml` lints (`unsafe_code = "deny"`, `clippy::pedantic`, `clippy::nursery`, `missing_debug_implementations`).

## 3. Verify
After implementation, always run Rust formatting before any tests or other checks. The verification script does this first, then runs tests and Clippy:

```bash
./.agents/skills/roadmap-task/scripts/verify.sh
```

It runs `cargo fmt --all`, `cargo test`, then `cargo clippy --all-targets -- -D warnings`. Fix all failures and warnings before finishing.

## 4. Update Docs & Finish
1. Check `[x]` on the completed task in [docs/ROADMAP.md](../../../docs/ROADMAP.md).
2. Add a concise bullet under the active phase in [docs/CHANGELOG.md](../../../docs/CHANGELOG.md) (changed files, summary, updated passing test count).
3. Update the test count and next recommended task line in [AGENTS.md](../../../AGENTS.md).
4. Re-run `./.agents/skills/roadmap-task/scripts/verify.sh` if any code changed, then commit (`feat(<scope>): <summary> (Phase X-Y)`) and push if requested.
