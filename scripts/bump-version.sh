#!/bin/bash
set -e

# Color codes for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to display usage
usage() {
    echo "Usage: $0 <major|minor|patch|M|m|p>"
    echo ""
    echo "Arguments:"
    echo "  major, M    Bump major version (x.0.0)"
    echo "  minor, m    Bump minor version (0.x.0)"
    echo "  patch, p    Bump patch version (0.0.x)"
    exit 1
}

# Check if argument is provided
if [ $# -eq 0 ]; then
    echo -e "${RED}Error: No version type specified${NC}"
    usage
fi

# Parse the version type argument
VERSION_TYPE=$1
case $VERSION_TYPE in
    major|M)
        BUMP_TYPE="major"
        ;;
    minor|m)
        BUMP_TYPE="minor"
        ;;
    patch|p)
        BUMP_TYPE="patch"
        ;;
    *)
        echo -e "${RED}Error: Invalid version type '$VERSION_TYPE'${NC}"
        usage
        ;;
esac

# Get current version from Cargo.toml
CARGO_FILE="Cargo.toml"
if [ ! -f "$CARGO_FILE" ]; then
    echo -e "${RED}Error: Cargo.toml not found${NC}"
    exit 1
fi

CURRENT_VERSION=$(grep '^version = ' "$CARGO_FILE" | head -1 | sed 's/version = "\(.*\)"/\1/')
if [ -z "$CURRENT_VERSION" ]; then
    echo -e "${RED}Error: Could not find version in Cargo.toml${NC}"
    exit 1
fi

echo -e "${YELLOW}Current version: $CURRENT_VERSION${NC}"

# Parse version components
IFS='.' read -r MAJOR MINOR PATCH <<< "$CURRENT_VERSION"

# Bump version based on type
case $BUMP_TYPE in
    major)
        MAJOR=$((MAJOR + 1))
        MINOR=0
        PATCH=0
        ;;
    minor)
        MINOR=$((MINOR + 1))
        PATCH=0
        ;;
    patch)
        PATCH=$((PATCH + 1))
        ;;
esac

NEW_VERSION="$MAJOR.$MINOR.$PATCH"
echo -e "${GREEN}New version: $NEW_VERSION${NC}"

# Get today's date
TODAY=$(date +%Y-%m-%d)

# Update Cargo.toml
echo "Updating Cargo.toml..."
sed -i "s/^version = \"$CURRENT_VERSION\"/version = \"$NEW_VERSION\"/" "$CARGO_FILE"

# Update man page (docs/bot.1)
MAN_FILE="docs/bot.1"
if [ -f "$MAN_FILE" ]; then
    echo "Updating man page..."
    # Update the header line which has format: .TH BOT 1 "October 2025" "Bot 0.1.0" "User Commands"
    sed -i "s/\"Bot [0-9]\+\.[0-9]\+\.[0-9]\+\"/\"Bot $NEW_VERSION\"/" "$MAN_FILE"
else
    echo -e "${YELLOW}Warning: Man page not found at $MAN_FILE${NC}"
fi

# Update README.md installation instructions
README_FILE="README.md"
if [ -f "$README_FILE" ]; then
    echo "Updating README.md installation instructions..."
    # Update download URLs in the installation section
    # These lines look like: wget https://github.com/rdgd/bot/releases/download/vX.Y.Z/bot-linux-amd64
    sed -i "s|releases/download/v[0-9]\+\.[0-9]\+\.[0-9]\+/|releases/download/v$NEW_VERSION/|g" "$README_FILE"
else
    echo -e "${YELLOW}Warning: README.md not found${NC}"
fi

# Update CHANGELOG.md
CHANGELOG_FILE="CHANGELOG.md"
if [ -f "$CHANGELOG_FILE" ]; then
    echo "Updating CHANGELOG.md..."

    # Create the new version section
    NEW_ENTRY="## [$NEW_VERSION] - $TODAY\n\n### Added\n\n### Changed\n\n### Fixed\n\n### Removed\n"

    # Insert the new entry after the [Unreleased] section
    # We'll use sed to find "## [Unreleased]" and insert after the next blank line
    awk -v new_entry="$NEW_ENTRY" '
        /^## \[Unreleased\]/ {
            print;
            getline;
            print;
            print new_entry;
            next
        }
        { print }
    ' "$CHANGELOG_FILE" > "$CHANGELOG_FILE.tmp" && mv "$CHANGELOG_FILE.tmp" "$CHANGELOG_FILE"

    # Update the comparison links at the bottom
    # Update [Unreleased] link to compare from new version
    sed -i "s/\[Unreleased\]: .*\/compare\/v.*\.\.\.HEAD/[Unreleased]: https:\/\/github.com\/rdgd\/bot\/compare\/v$NEW_VERSION...HEAD/" "$CHANGELOG_FILE"

    # Add new version link (insert before the last line if it's a version link)
    if grep -q "^\[$CURRENT_VERSION\]:" "$CHANGELOG_FILE"; then
        sed -i "/^\[$CURRENT_VERSION\]:/i [$NEW_VERSION]: https://github.com/rdgd/bot/releases/tag/v$NEW_VERSION" "$CHANGELOG_FILE"
    else
        echo "[$NEW_VERSION]: https://github.com/rdgd/bot/releases/tag/v$NEW_VERSION" >> "$CHANGELOG_FILE"
    fi
else
    echo -e "${YELLOW}Warning: CHANGELOG.md not found${NC}"
fi

echo ""
echo -e "${GREEN} Version bumped from $CURRENT_VERSION to $NEW_VERSION${NC}"
echo ""
