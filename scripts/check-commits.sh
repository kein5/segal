#!/usr/bin/env bash
set -euo pipefail

if (( $# < 1 || $# > 2 )); then
    echo "Usage: $0 BASE [HEAD]" >&2
    exit 2
fi

pattern='^(feat|fix|docs|test|refactor|perf|build|ci|chore|style|revert)(\([^()[:space:]]+\))?!?: [[:space:]]*[^[:space:]]'
commits=$(git log --no-merges --format='%h %s' "$1..${2:-HEAD}" --)
status=0
while read -r sha subject; do
    [[ -z $sha || $subject =~ $pattern ]] && continue
    printf 'Invalid commit %s: %s\n' "$sha" "$subject" >&2
    status=1
done <<< "$commits"

if (( status )); then
    echo 'Expected type(scope): description, e.g. fix(fonts): preserve the family name' >&2
fi
exit "$status"
