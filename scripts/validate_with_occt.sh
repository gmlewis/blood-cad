#!/bin/sh
# Validate a STEP file with Open CASCADE via occt-draw (Linux) or DRAWEXE (macOS).
# Optional external tool: exits 1 with an install hint when neither binary is on PATH.
set -eu

if [ "$#" -lt 1 ]; then
    echo "Usage: $(basename "$0") <file.step> [shape-name]" >&2
    echo "Example: $(basename "$0") /tmp/hello-cube.step" >&2
    echo "Example: $(basename "$0") tests/fixtures/simple-box.step a" >&2
    exit 2
fi

STEP_PATH="$1"
SHAPE_NAME="${2:-a}"

if command -v occt-draw >/dev/null 2>&1; then
    OCCT_BIN="occt-draw"
elif command -v DRAWEXE >/dev/null 2>&1; then
    OCCT_BIN="DRAWEXE"
else
    echo "Error: 'occt-draw' or 'DRAWEXE' not found on PATH." >&2
    echo "Install Open CASCADE (e.g. 'brew install opencascade' on macOS)." >&2
    exit 1
fi

if [ ! -f "$STEP_PATH" ]; then
    echo "Error: STEP file not found: $STEP_PATH" >&2
    exit 1
fi

STEP_PATH_ESCAPED=$(printf '%s' "$STEP_PATH" | sed 's/"/\\"/g')
DRAW_CMD="pload ALL; testreadstep \"${STEP_PATH_ESCAPED}\" ${SHAPE_NAME}; nbshapes ${SHAPE_NAME}; checkshape ${SHAPE_NAME};"

OUTPUT="$("$OCCT_BIN" -b -c "$DRAW_CMD")"
printf '%s\n' "$OUTPUT"

NBSHAPES_LINE=$(printf '%s\n' "$OUTPUT" | grep -E "NbShapes" | head -n1 || true)
if [ -n "$NBSHAPES_LINE" ]; then
    NBSHAPES_SUM=$(printf '%s' "$NBSHAPES_LINE" | tr -cd '0-9 ' | tr ' ' '\n' | awk '{s+=$1} END {print s+0}')
    if [ "$NBSHAPES_SUM" -eq 0 ]; then
        echo "Validation failed: OCCT reported zero topology (nbshapes=0)." >&2
        exit 1
    fi
fi

if printf '%s\n' "$OUTPUT" | grep -q "This shape seems to be valid"; then
    exit 0
fi

echo "Validation failed: OCCT checkshape did not report a valid shape." >&2
exit 1
