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

if [ ! -d "addons/gut" ]; then
    echo -e "${YELLOW}Warning: GUT not found in addons/gut${NC}"
    echo "Install from: https://github.com/bitwes/Gut"
    echo ""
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

echo ""
if [ $exit_code -eq 0 ]; then
    echo -e "${GREEN}All tests passed${NC}"
else
    echo -e "${RED}Tests failed (exit code: $exit_code)${NC}"
fi

exit $exit_code
