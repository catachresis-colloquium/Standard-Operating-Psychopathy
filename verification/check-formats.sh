#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
check() {
    local file
    while IFS= read -r -d '' file; do
        case "$file" in
            *.yaml|*.yml) kyq validate --from kyaml "$file" ;;
            *.jsonl) ijson-jcs check-jsonl "$file" ;;
            *.json) ijson-jcs check --profile estate-file "$file" ;;
        esac
    done
}
git ls-files -z -- '*.yaml' '*.yml' '*.json' '*.jsonl' | check
