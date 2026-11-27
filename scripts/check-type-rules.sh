#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

FAIL=0

# R2: no type aliases at all.
if grep -rnE '(^|[^a-zA-Z0-9_])type[[:space:]]+[A-Za-z_][A-Za-z0-9_]*[[:space:]]*=' crates/ bin/ 2>/dev/null | grep -v '=>' ; then
    echo "R2 violation: type alias found (see above)" >&2
    FAIL=1
fi

# No derive macros anywhere (ignore comments).
if grep -rn '#\[derive' crates/ bin/ 2>/dev/null | grep -v '^[^:]*:[0-9]*:[[:space:]]*//' ; then
    echo "R2 violation: #[derive(...)] found (see above)" >&2
    FAIL=1
fi

# No anonymous struct types declared inline as field types (ignore comments).
if grep -rn 'struct {' crates/ bin/ 2>/dev/null | grep -v '^[^:]*:[0-9]*:[[:space:]]*//' | grep -v '//!' ; then
    echo "R1 violation: inline anonymous struct found (see above)" >&2
    FAIL=1
fi

# No f64 fields in dcn-base or dcn-model. Conversion method params are fine,
# but a stored field of type f64 is not.
if grep -rnE 'pub[[:space:]]+[a-z_]+[[:space:]]*:[[:space:]]*f64' crates/dcn-base/src crates/dcn-model/src 2>/dev/null; then
    echo "R7 violation: f64 field in base/model (see above)" >&2
    FAIL=1
fi

# No FromStr impls.
if grep -rn 'impl.*FromStr' crates/ bin/ 2>/dev/null; then
    echo "R2 violation: FromStr impl found (see above)" >&2
    FAIL=1
fi

# No Iterator impls.
if grep -rn 'impl.*Iterator' crates/ bin/ 2>/dev/null; then
    echo "R2 violation: Iterator impl found (see above)" >&2
    FAIL=1
fi

if [ "$FAIL" -ne 0 ]; then
    exit 1
fi
echo "type rules: OK"
