#!/bin/bash
# Runs the GDScript unit tests in a throwaway Godot project laid out like a real
# install: the plugin in addons/godotbot/ (its scripts preload themselves from
# there), GUT in addons/gut/, and the tests in tests/.
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
NC='\033[0m'

GODOT="${GODOT:-godot}"

if ! command -v "$GODOT" &> /dev/null; then
    echo -e "${RED}Error: Godot executable not found${NC}"
    echo "Set GODOT=/path/to/godot or add godot to PATH"
    exit 1
fi

echo -e "${GREEN}Running Godotbot Unit Tests${NC}"
echo "====================================="
echo ""

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
SRC_DIR="$PROJECT_ROOT/godot"

WORK_DIR=$(mktemp -d)
trap 'rm -rf "$WORK_DIR"' EXIT

mkdir -p "$WORK_DIR/addons"
cp -r "$SRC_DIR/src" "$WORK_DIR/addons/godotbot"
cp -r "$SRC_DIR/tests" "$WORK_DIR/tests"

# A GUT checkout in godot/addons/gut (gitignored) is reused if present
GUT_VERSION="v9.5.0"
if [ -d "$SRC_DIR/addons/gut" ]; then
    cp -r "$SRC_DIR/addons/gut" "$WORK_DIR/addons/gut"
else
    echo "Downloading GUT ${GUT_VERSION}..."
    if command -v curl &> /dev/null; then
        curl -sSL "https://github.com/bitwes/Gut/archive/refs/tags/${GUT_VERSION}.tar.gz" -o "$WORK_DIR/gut.tar.gz"
    elif command -v wget &> /dev/null; then
        wget -q "https://github.com/bitwes/Gut/archive/refs/tags/${GUT_VERSION}.tar.gz" -O "$WORK_DIR/gut.tar.gz"
    else
        echo -e "${RED}Error: curl or wget required to download GUT${NC}"
        exit 1
    fi
    tar -xzf "$WORK_DIR/gut.tar.gz" -C "$WORK_DIR"
    mv "$WORK_DIR/Gut-${GUT_VERSION#v}/addons/gut" "$WORK_DIR/addons/gut"
    rm -rf "$WORK_DIR/gut.tar.gz" "$WORK_DIR/Gut-${GUT_VERSION#v}"
fi

cat > "$WORK_DIR/project.godot" <<'EOF'
config_version=5

[application]

config/name="godotbot-tests"
EOF

LOG_LEVEL=""
if [ "$1" = "--verbose" ] || [ "$1" = "-v" ]; then
    echo "Running in verbose mode..."
    LOG_LEVEL="-glog=3"
fi

# Build the global class cache (GutTest, Bot, ...) before running scripts
"$GODOT" --headless --path "$WORK_DIR" --import > /dev/null 2>&1 || true

exit_code=0
"$GODOT" --headless --path "$WORK_DIR" -s res://addons/gut/gut_cmdln.gd \
    -gdir=res://tests \
    $LOG_LEVEL \
    -gexit || exit_code=$?

echo ""
if [ $exit_code -eq 0 ]; then
    echo -e "${GREEN}All tests passed${NC}"
else
    echo -e "${RED}Tests failed (exit code: $exit_code)${NC}"
fi

exit $exit_code
