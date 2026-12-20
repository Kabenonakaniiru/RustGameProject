# Agent Customizations

このディレクトリは、Copilot CLI と Antigravity が共通利用するプロジェクト固有のカスタマイズです。

- スキル: `.agents/skills/*/SKILL.md`
- スクリプト: `.agents/skills/*/scripts/`
- 開発ルール: リポジトリルートの `AGENTS.md`
- タスク計画: `docs/ROADMAP.md`

DevContainer 作成時、`.devcontainer/post-create.sh` が
`.agents/scripts/sync-antigravity-skills.sh` を実行し、ワークスペーススキルを
`~/.gemini/config/skills/` にリンクします。Antigravity はワークスペース直下の
`.agents/` を直接検出するため、ワークスペース内のスキルは同期なしでも利用できます。
