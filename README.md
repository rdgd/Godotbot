# Godotbot

Your friendly helper robot for Godot projects - a CLI for managing Godot dependencies.

## Table of Contents
- [Overview](#overview)
- [Installation](#installation)
  - [From Binary Release](#from-binary-release-recommended)
  - [From Source](#from-source)
- [How to Use](#how-to-use)
  - [Example Botfile](#example-botfile)
- [Features](#features)
  - [Lockfile](#lockfile)
  - [Private Repositories](#private-repositories)
  - [Man Page](#man-page)
  - [Recommended .gitignore](#recommended-gitignore)
- [Motivation](#motivation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)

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

---

# Features

## Lockfile
After running `bot install`, a `Botfile.lock` file will be generated. This lockfile:
- Records the exact versions of all installed dependencies
- Should be committed to version control for reproducible builds
- Is automatically updated on each install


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
The man page is embedded in the binary! After installation:
```bash
man bot
```

The man page includes:
- Complete command reference
- Configuration options
- Botfile format specification
- Examples and best practices 


## Recommended .gitignore
```
addons/          # Don't commit installed dependencies
```

**Do commit:** `Botfile` and `Botfile.lock`
