# Godotbot

[![](https://dcbadge.limes.pink/api/server/GJ7a63Mqmv)](https://discord.gg/GJ7a63Mqmv)

Do you wish you could simply `require('some-library')` in GDScript? Well now you can. It's your friendly helper robot for Godot projects - it's godotbot.

A CLI for managing Godot packages, an editor plugin for GUI management of plugins, and a dependency loading library for GDScript all rolled into one. 

## Table of Contents
- [Overview](#overview)
- [Installation](#installation)
  - [From Binary Release](#from-binary-release-recommended)
  - [From Source](#from-source)
- [How to Use](#how-to-use)
  - [Example Botfile](#example-botfile)
  - [Private Repositories](#private-repositories)
  - [Man Page](#man-page)
- [Commands](#commands)
  - [Basic Commands](#basic-commands)
  - [Configuration Commands](#configuration-commands)
  - [Utility Commands](#utility-commands)
  - [Environment Variables](#environment-variables)
- [Features](#features)
  - [Recommended .gitignore](#recommended-gitignore)
---

## Overview
Godotbot is your friendly helper robot for Godot projects; a CLI for managing Godot dependencies.

### How it works
Given a github author, project, and release tag, it will download and unzip the contents into your project's `addons/` folder. See the Usage section below for more.

# Installation

## From Binary Release (Recommended)

### Linux/macOS
```bash
# Download for your platform
wget https://github.com/rdgd/bot/releases/download/v0.1.0/bot-linux-amd64
# or
wget https://github.com/rdgd/bot/releases/download/v0.1.0/bot-macos-amd64

# Install
chmod +x bot-*
sudo mv bot-* /usr/local/bin/bot
sudo bot install-completions # registers manpage and autocompletions for popular shells (bash, zsh)
```

### Windows
1. Download [bot-windows-amd64.exe](https://github.com/rdgd/bot/releases/latest)
2. Rename to `bot.exe`
3. Move to a directory in your PATH (e.g., `C:\Program Files\bot\`)
4. Add to PATH if needed: System Properties → Environment Variables → Path → Add directory

**Note:** Man page installation on Windows requires WSL, Git Bash, or similar Unix-like environment.

## From Source
```bash
# Clone and build
git clone https://github.com/your-username/bot
cd bot
cargo build --release

# Install
sudo cp target/release/bot /usr/local/bin/
sudo bot install-completions
```

# How to use
Bot uses a `Botfile` to define dependencies. Right now `[deps]` is the only required section. In this section, dependencies are defined by a key `github-username/repo-name` with a value of a valid github tag.

1. Run command `bot init` or create a `Botfile` in the root of your project.
2. Add your dependencies to the `Botfile` file manually or use the command `bot add ${github-username/repo-name} ${valid-tag}`
3. Run command `bot install`

In the `[deps]` section, the keys are `github-username/repo-name` and the values are any valid tag.

## Example `Botfile`
```ini
[package]
name = "my-project"
version = "0.1.0"

[deps]
dialogic-godot/dialogic = "v2.0"
ramokz/phantom-camera = "v0.7.0"
path:../my-local-addon = "local"
```

**Package Sources:**
- GitHub: `author/project = "version"`
- Local path: `path:../relative/path = "any-version"`

Local paths are copied directly into `addons/` without downloading.

## Private Repositories
Bot supports private GitHub repositories using Personal Access Tokens (PAT).

### Setup Authentication

**Option 1: Config File (Recommended)**
```bash
# Create a token at https://github.com/settings/tokens with 'repo' scope
bot config set github-token ghp_xxxxxxxxxxxx

# Verify it's set
bot config get github-token
# Output: github-token = ghp_...xxxx (masked)
```

**Option 2: Environment Variable**
```bash
# Set token for single command
GITHUB_TOKEN=ghp_xxxxxxxxxxxx bot install

# Or export for session
export GITHUB_TOKEN=ghp_xxxxxxxxxxxx
bot install
```

**Creating a GitHub Token:**
1. Go to https://github.com/settings/tokens
2. Click "Generate new token" → "Generate new token (classic)"
3. Give it a name (e.g., "Bot CLI")
4. Select scope: `repo` (Full control of private repositories)
5. Generate and copy the token
6. Configure bot: `bot config set github-token ghp_YOUR_TOKEN`

The token is stored securely in `~/.bot/config` (Unix/macOS) or `%USERPROFILE%\.bot\config` (Windows). Environment variables take precedence over config file.

## Man Page

The man page is embedded in the binary! If you followed all the installation instructions above, including `bot install-completions` then you can run the command:

```bash
man bot
```

---

# Commands

## Basic Commands

### `bot init`
Create a new `Botfile` in the current directory.

```bash
bot init
```

Creates a template Botfile with the following structure:
```ini
[package]
name = "my-project"
version = "0.1.0"

[deps]
```

### `bot add <author/project> <version>`
Add a dependency to the Botfile (or update existing version).

**Arguments:**
- `<author/project>` - GitHub repository in format `author/project`
- `<version>` - Git tag version (e.g., `v1.0.0`, `v2.0`)

**Examples:**
```bash
bot add dialogic-godot/dialogic v2.0
bot add ramokz/phantom-camera v0.7.0
```

**Behavior:**
- Creates Botfile if it doesn't exist
- Updates existing dependency versions

### `bot install`
Download and install all dependencies from the Botfile.

```bash
bot install

# With private repository access
GITHUB_TOKEN=ghp_xxx bot install
```

**What it does:**
- Resolves transitive dependencies (dependencies of dependencies)
- Detects and reports version conflicts
- Downloads packages in parallel using all CPU cores
- Uses cache (`~/.bot/cache` on Unix/macOS, `%USERPROFILE%\.bot\cache` on Windows) for faster re-installs
- Skips nested `addons/` and `.godot/` directories during extraction
- Labels packages as direct or transitive
- Shows download progress with ETA

### `bot list`
Display all dependencies from the Botfile and their installation status.

```bash
bot list
```

Shows whether each package is installed in the addons/ directory.

### `bot remove <author/project> [--keep]`
Remove a dependency from the Botfile.

```bash
bot remove dialogic-godot/dialogic
bot remove ramokz/phantom-camera --keep  # Keep addon files
```

**Behavior:**
- Removes entry from Botfile
- Deletes package from `addons/` by default
- Use `--keep` flag to preserve addon files

### `bot verify`
Verify all Botfile dependencies exist on GitHub.

```bash
bot verify
```

Checks that each package version exists and can be downloaded. Useful for CI/CD validation.

### `bot outdated`
Check for newer versions of dependencies.

```bash
bot outdated
```

Queries GitHub releases API to find available updates. Respects GitHub token for rate limiting.

### `bot update [author/project...]`
Update dependencies to latest GitHub releases.

```bash
bot update                           # Update all packages
bot update dialogic-godot/dialogic   # Update specific package
```

**Behavior:**
- Fetches latest release tags from GitHub
- Updates Botfile with new versions
- Preserves existing versions if already latest
- Does not install - run `bot install` afterward

## Configuration Commands

### `bot config set <key> <value>`
Set configuration values.

**Supported Keys:**
- `github-token` - Personal Access Token for private repositories

**Example:**
```bash
bot config set github-token ghp_xxxxxxxxxxxx
```

**Config Location:**
- Unix/macOS: `~/.bot/config`
- Windows: `%USERPROFILE%\.bot\config`

### `bot config get <key>`
Retrieve configuration values.

**Example:**
```bash
bot config get github-token
# Output: github-token = ghp_...xxxx (masked)
```

**Note:** Sensitive values (like `github-token`) are masked in output, showing only the first and last 4 characters.

## Utility Commands

### `bot upgrade`
Upgrade bot to the latest version.

```bash
bot upgrade
```

**Behavior:**
- Checks GitHub releases for newer versions
- Prompts for confirmation (default: yes)
- Downloads appropriate binary for your platform (Linux/macOS/Windows)
- Automatically replaces current binary
- Creates backup of current version

**Startup Check:**
Bot automatically checks for updates on startup and displays a notification if a newer version is available. Run `bot upgrade` to install the update.

**Supported Platforms:**
- Linux (x86_64, aarch64)
- macOS (x86_64, aarch64/Apple Silicon)
- Windows (x86_64)

### `bot clean`
Clear the global package cache.

```bash
bot clean
```

**Cache Location:**
- Unix/macOS: `$HOME/.bot/cache`
- Windows: `%USERPROFILE%\.bot\cache`

Removes the entire cache directory to free disk space. The cache stores packages as `{author}-{project}-{version}.tar.gz`.

### `bot install-completions`
Install man page and shell completions.

```bash
sudo bot install-completions
```

**Installs:**
- Man page to `/usr/local/share/man/man1/bot.1`
- Shell auto-completion support
- Updates man database

After installation, you can access the man page with `man bot`.

### `bot help`
Display help information.

```bash
bot help
# or simply
bot
```

## Environment Variables

### `GITHUB_TOKEN`
GitHub Personal Access Token for accessing private repositories.

```bash
# Use for a single command
GITHUB_TOKEN=ghp_xxx bot install

# Or export for entire session
export GITHUB_TOKEN=ghp_xxx
bot install
```

**Note:** Environment variable takes precedence over config file value.

## Global Flags

### `--verbose` / `-v`
Enable verbose logging for detailed operation output.

```bash
bot -v install
bot --verbose outdated
```

### `--quiet` / `-q`
Suppress all non-error output.

```bash
bot -q install
bot --quiet update
```

Flags must appear before the command name.

---

# Features

## Dependency Resolution
- **Transitive dependencies**: Automatically installs dependencies of dependencies
- **Version conflict detection**: Warns when multiple packages require different versions
- **Conflict resolution**: Prioritizes first-resolved version in conflict scenarios

## Performance
- **Parallel downloads**: Downloads multiple packages simultaneously using rayon
- **Global cache**: Avoids re-downloading (`~/.bot/cache`)
- **Progress tracking**: Real-time download progress with ETA

## Directory Flattening
- Skips nested `addons/` directories during extraction
- Skips `.godot/` directories to avoid unnecessary files
- Ensures clean addon structure in your project

## Package Sources
- **GitHub releases**: Standard `author/project = "version"` format
- **Local paths**: `path:../relative/path` for development workflows

# Recommended .gitignore
```
addons/          # Don't commit installed dependencies
```

**Do commit:** `Botfile`
