#!/bin/bash

# Test script to simulate what the pre-commit hook does

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

echo -e "${YELLOW}Testing pre-commit hook logic...${NC}"
echo ""

# Get current version
CURRENT_VERSION=$(grep '^version = ' Cargo.toml | head -1 | sed 's/version = "\(.*\)"/\1/')
echo "Current Cargo.toml version: $CURRENT_VERSION"

# Get HEAD version
HEAD_VERSION=$(git show HEAD:Cargo.toml 2>/dev/null | grep '^version = ' | head -1 | sed 's/version = "\(.*\)"/\1/' || echo "")
echo "HEAD Cargo.toml version: $HEAD_VERSION"
echo ""

if [ "$CURRENT_VERSION" != "$HEAD_VERSION" ]; then
    echo -e "${GREEN}Version changed: $HEAD_VERSION → $CURRENT_VERSION${NC}"
    TAG_NAME="v$CURRENT_VERSION"

    # Check if tag exists
    if git rev-parse "$TAG_NAME" >/dev/null 2>&1; then
        echo -e "${YELLOW}Tag $TAG_NAME already exists${NC}"
        exit 0
    fi

    echo "Extracting changelog for $CURRENT_VERSION..."

    # Extract changelog
    CHANGELOG=$(awk -v ver="$CURRENT_VERSION" '
        BEGIN { in_section=0; found=0 }
        /^## \[/ {
            if (in_section) exit
            if ($0 ~ "\\[" ver "\\]") {
                in_section=1
                found=1
                next
            }
        }
        in_section && /^## / { exit }
        in_section && /^\[.*\]:/ { exit }
        in_section {
            if (length($0) > 0 || prev_was_content) {
                print
                if (length($0) > 0) prev_was_content=1
                else prev_was_content=0
            }
        }
        END { if (found == 0) exit 1 }
    ' CHANGELOG.md 2>/dev/null) || true
    CHANGELOG_STATUS=$?

    echo "Changelog extraction status: $CHANGELOG_STATUS"

    if [ $CHANGELOG_STATUS -eq 0 ] && [ -n "$CHANGELOG" ]; then
        echo -e "${GREEN}✓ Changelog extracted successfully:${NC}"
        echo "---"
        echo "$CHANGELOG"
        echo "---"
        echo ""
        echo -e "${GREEN}Tag $TAG_NAME would be created${NC}"
    else
        echo -e "${YELLOW}⚠ No changelog found, would use default message${NC}"
    fi
else
    echo -e "${YELLOW}No version change detected${NC}"
fi
