#!/usr/bin/env bash
# lint-commit-msg.sh — enforce Conventional Commits formatting.
# Usage: scripts/lint-commit-msg.sh <commit-msg-file>  (or stdin / "-")
set -euo pipefail

if [ "$#" -ge 1 ] && [ "$1" != "-" ]; then
    mapfile -t raw < "$1"
else
    mapfile -t raw
fi

# Drop git comment lines and trailing blank lines.
lines=()
for l in "${raw[@]}"; do
    case "$l" in \#*) continue ;; esac
    lines+=("$l")
done
while [ "${#lines[@]}" -gt 0 ] && [ -z "${lines[-1]}" ]; do
    unset 'lines[-1]'
done

fail() {
    local rule="$1" got="$2"
    printf '[ commit-msg ] FAILED: %s\n' "$rule"
    printf 'got: %s\n' "$got"
    printf 'expected: type(scope): subject — see .gitmessage\n'
    printf 'detail: AGENTS.md#Project Development Workflow\n'
    exit 1
}

if [ "${#lines[@]}" -eq 0 ]; then
    fail "subject format" ""
fi

subject="${lines[0]}"

# Reject WIP-prefixed subjects.
if [[ "${subject^^}" == WIP* ]]; then
    fail "WIP prefix" "$subject"
fi

re='^(feat|fix|docs|style|refactor|perf|test|tests|build|ci|chore|revert|plan|bench|backend|frontend|spec|quint|openapi|tooling)(\(.+\))?(!)?: .+'
if ! [[ "$subject" =~ $re ]]; then
    fail "subject format" "$subject"
fi

# First character after ": " must be lowercase letter or digit.
rest="${subject#*: }"
first="${rest:0:1}"
if ! [[ "$first" =~ [a-z0-9] ]]; then
    fail "subject lowercase" "$subject"
fi

if [ "${#subject}" -gt 72 ]; then
    fail "subject length" "$subject"
fi

if [[ "$subject" == *. ]]; then
    fail "subject trailing period" "$subject"
fi

# Body checks.
if [ "${#lines[@]}" -gt 1 ]; then
    if [ -n "${lines[1]}" ]; then
        fail "blank line after subject" "${lines[1]}"
    fi
    i=2
    while [ "$i" -lt "${#lines[@]}" ]; do
        line="${lines[$i]}"
        if [ -n "$line" ]; then
            exempt=0
            if [[ "$line" =~ https?:// ]]; then
                exempt=1
            fi
            case "$line" in
                Co-authored-by:*|Signed-off-by:*) exempt=1 ;;
            esac
            if [ "$exempt" -eq 0 ] && [ "${#line}" -gt 72 ]; then
                fail "body line length" "$line"
            fi
        fi
        i=$((i + 1))
    done
fi

exit 0
