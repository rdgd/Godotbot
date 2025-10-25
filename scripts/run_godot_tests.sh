#!/bin/bash
set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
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
cd "$PROJECT_ROOT/godot" || exit 1

GUT_VERSION="v9.5.0"
GUT_INSTALLED=false

if [ ! -d "addons/gut" ]; then
    echo "Downloading GUT ${GUT_VERSION}..."

    TEMP_DIR=$(mktemp -d)
    trap "rm -rf $TEMP_DIR" EXIT

    if command -v curl &> /dev/null; then
        curl -L "https://github.com/bitwes/Gut/archive/refs/tags/${GUT_VERSION}.tar.gz" -o "$TEMP_DIR/gut.tar.gz"
    elif command -v wget &> /dev/null; then
        wget "https://github.com/bitwes/Gut/archive/refs/tags/${GUT_VERSION}.tar.gz" -O "$TEMP_DIR/gut.tar.gz"
    else
        echo -e "${RED}Error: curl or wget required to download GUT${NC}"
        exit 1
    fi

    echo "Extracting GUT..."
    mkdir -p addons
    tar -xzf "$TEMP_DIR/gut.tar.gz" -C "$TEMP_DIR"
    mv "$TEMP_DIR/Gut-${GUT_VERSION#v}/addons/gut" addons/

    GUT_INSTALLED=true
    echo -e "${GREEN}GUT ${GUT_VERSION} installed${NC}"
fi

LOG_LEVEL=""
if [ "$1" = "--verbose" ] || [ "$1" = "-v" ]; then
    echo "Running in verbose mode..."
    LOG_LEVEL="-glog=3"
fi

"$GODOT" --headless -s addons/gut/gut_cmdln.gd \
    -gdir=res://tests \
    $LOG_LEVEL \
    -gexit

exit_code=$?

if [ "$GUT_INSTALLED" = true ]; then
    echo "Cleaning up GUT installation..."
    rm -rf addons/gut
fi

echo ""
if [ $exit_code -eq 0 ]; then
    echo -e "${GREEN}All tests passed${NC}"
else
    echo -e "${RED}Tests failed (exit code: $exit_code)${NC}"
fi

exit $exit_code
