# Godotbot

Your friendly helper robot for Godot projects - a CLI for managing Godot dependencies.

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
  - [Lockfile](#lockfile)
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
```
[package]
name = "my-project"
version = "0.1.0"

[deps]
dialogic-godot/dialogic = "v2.0"
ramokz/phantom-camera = "v0.7.0"
```

The `[package]` section is non-functional at the moment. Optional.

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

The token is stored securely in `~/.bot/config`. Environment variables take precedence over config file.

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
```toml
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
- Validates package format (must contain `/`)

### `bot install`
Download and install all dependencies from the Botfile.

```bash
bot install

# With private repository access
GITHUB_TOKEN=ghp_xxx bot install
```

**What it does:**
- Reads dependencies from `[deps]` section in Botfile
- Creates `addons/` directory in project root
- Downloads packages from GitHub releases (as tar.gz)
- Uses cache (`~/.bot/cache`) for faster re-installs
- Generates `Botfile.lock` with exact versions
- Shows download progress with ETA

## Configuration Commands

### `bot config set <key> <value>`
Set configuration values.

**Supported Keys:**
- `github-token` - Personal Access Token for private repositories

**Example:**
```bash
bot config set github-token ghp_xxxxxxxxxxxx
```

**Config Location:** `~/.bot/config`

### `bot config get <key>`
Retrieve configuration values.

**Example:**
```bash
bot config get github-token
# Output: github-token = ghp_...xxxx (masked)
```

**Note:** Sensitive values (like `github-token`) are masked in output, showing only the first and last 4 characters.

## Utility Commands

### `bot clean`
Clear the global package cache.

```bash
bot clean
```

**Cache Location:** `~/.bot/cache`

Removes the entire cache directory to free disk space. The cache stores packages as `{author}-{project}-{version}.tar.gz`.

### `bot install-completions`
Install man page and shell completions.

```bash
sudo bot install-completions
```

**Requires:** sudo privileges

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

Shows available commands, usage examples, and ASCII art banner.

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

---

# Features

## Lockfile
After running `bot install`, a `Botfile.lock` file will be generated. This lockfile:
- Records the exact versions of all installed dependencies
- Should be committed to version control for reproducible builds
- Is automatically updated on each install


## Recommended .gitignore
```
addons/          # Don't commit installed dependencies
```

**Do commit:** `Botfile` and `Botfile.lock`
