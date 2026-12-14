#!/usr/bin/env sh

set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)"
PY_SCRIPT="${SCRIPT_DIR}/vise-manage.py"

if [ ! -f "$PY_SCRIPT" ]; then
    printf 'Error: Could not find %s\n' "$PY_SCRIPT" >&2
    exit 1
fi

PYTHON_BIN=""
for candidate in python3 python; do
    if command -v "$candidate" >/dev/null 2>&1; then
        if "$candidate" -c 'import sys; sys.exit(0 if sys.version_info[0] == 3 else 1)' >/dev/null 2>&1; then
            PYTHON_BIN="$candidate"
            break
        fi
    fi
done

if [ -z "$PYTHON_BIN" ]; then
    printf 'Error: Python 3 is required to run vise-manage. Install python3 (3.8+) and retry.\n' >&2
    exit 1
fi

exec "$PYTHON_BIN" "$PY_SCRIPT" "$@"
