#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/../../../.." && pwd)"
roadmap="${1:-$repo_root/docs/ROADMAP.md}"

if [ ! -f "$roadmap" ]; then
    printf 'Roadmap file not found: %s\n' "$roadmap" >&2
    exit 2
fi

awk '
    /^- \[ \]/ {
        if (found) {
            exit
        }
        found = 1
    }
    found {
        print
    }
    END {
        if (!found) {
            exit 1
        }
    }
' "$roadmap" || {
    printf 'No unchecked roadmap task found in %s\n' "$roadmap" >&2
    exit 1
}
