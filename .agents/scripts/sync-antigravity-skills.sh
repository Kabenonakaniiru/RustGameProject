#!/bin/bash
set -euo pipefail

workspace_dir="${1:-}"
if [ -z "$workspace_dir" ]; then
    workspace_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
fi

source_dir="$workspace_dir/.agents/skills"
target_dir="${HOME}/.gemini/config/skills"

mkdir -p "$target_dir"

count=0
if [ -d "$source_dir" ]; then
    find "$source_dir" -mindepth 1 -maxdepth 1 -type d -print0 |
        while IFS= read -r -d '' skill_dir; do
            skill_name="$(basename "$skill_dir")"
            ln -sfn "$skill_dir" "$target_dir/$skill_name"
            printf 'linked %s\n' "$skill_name"
        done
fi
