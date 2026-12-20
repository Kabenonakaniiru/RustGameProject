#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

test_log="$tmp_dir/cargo-test.log"
clippy_log="$tmp_dir/cargo-clippy.log"
format_log="$tmp_dir/cargo-fmt.log"

if ! (cd "$repo_root" && cargo fmt --all) >"$format_log" 2>&1; then
    printf 'Formatting: FAILED\n'
    cat "$format_log"
    exit 1
fi

printf 'Formatting: passed\n'

if ! (cd "$repo_root" && cargo test --quiet) >"$test_log" 2>&1; then
    printf 'Tests: FAILED\n'
    cat "$test_log"
    exit 1
fi

printf 'Tests: '
test_summary="$(sed -n 's/^test result: //p' "$test_log")"
if [ -n "$test_summary" ]; then
    printf '%s\n' "$test_summary"
else
    printf 'passed (no test result summary found)\n'
fi

if ! (cd "$repo_root" && cargo clippy --all-targets -- -D warnings) >"$clippy_log" 2>&1; then
    printf 'Clippy: FAILED\n'
    cat "$clippy_log"
    exit 1
fi

printf 'Clippy: passed\n'
