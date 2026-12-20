#!/bin/bash
# DevContainer 初回作成時の CLI ツール・設定永続化セットアップスクリプト
set -euo pipefail

# 1. マウント先の親ディレクトリを含めて所有権を vscode ユーザーへ揃える
#    （Docker ボリュームマウント時に未作成の親ディレクトリが root 所有になる問題の対策）
sudo mkdir -p \
    "$HOME/.gemini/antigravity-cli" \
    "$HOME/.gemini/config/skills" \
    "$HOME/.local/bin" \
    "$HOME/.local/share/keyrings" \
    "$HOME/.config/git" \
    "$HOME/.config/gh" \
    "$HOME/.copilot" \
    "$HOME/.shell-history" \
    "$HOME/.shell-config"

sudo chown -R "$(id -un):$(id -gn)" \
    "$HOME/.gemini" \
    "$HOME/.local" \
    "$HOME/.config" \
    "$HOME/.copilot" \
    "$HOME/.shell-history" \
    "$HOME/.shell-config"

# 2. シェル履歴・設定ファイルの永続化
touch "$HOME/.shell-history/.bash_history"

for file in .bashrc .bash_profile .bash_aliases; do
    if [ -e "$HOME/$file" ] && [ ! -L "$HOME/$file" ] && [ ! -e "$HOME/.shell-config/$file" ]; then
        cp "$HOME/$file" "$HOME/.shell-config/$file"
    fi
    if [ -f "$HOME/.shell-config/$file" ]; then
        ln -sfn "$HOME/.shell-config/$file" "$HOME/$file"
    fi
done

if [ -f "$HOME/.bashrc" ] && ! grep -q 'HISTFILE=' "$HOME/.bashrc"; then
    printf '\nexport HISTFILE="$HOME/.shell-history/.bash_history"\nexport HISTSIZE=10000\nexport HISTFILESIZE=100000\n' >> "$HOME/.bashrc"
fi

# 3. ~/.local/bin を PATH に通した状態で両 CLI を非 root（vscode ユーザー）で導入
#    - sudo を使わないことで /usr/bin や /usr/local/bin の権限衝突を回避
#    - VS Code の copilot-shim に誤判定されないよう ~/.local/bin/copilot を明示チェック
export PATH="$HOME/.local/bin:$PATH"

curl -fsSL https://antigravity.google/cli/install.sh | bash

if [ ! -x "$HOME/.local/bin/copilot" ]; then
    curl -fsSL https://gh.io/copilot-install | PREFIX="$HOME/.local" bash
fi

# 4. ワークスペースの共有スキルを Antigravity のグローバルスキル領域へ同期
if [ -f "${containerWorkspaceFolder:-$PWD}/.agents/scripts/sync-antigravity-skills.sh" ]; then
    bash "${containerWorkspaceFolder:-$PWD}/.agents/scripts/sync-antigravity-skills.sh"
fi
