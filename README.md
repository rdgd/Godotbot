# Overview
This project is a CLI for managing Godot dependencies. Given a github author, project, and release tag, it will download and unzip the contents into your project's `addons/` folder.

This tool does not hook into any central registry.

## Motivation
1. I worked on a game and I would like to reuse components of it and didn't see a super clear path forward for that other than copy-pasta.
2. I like feeling like a wizard by way of interacting with a terminal. Sue me! I also like being able to commit a declaration of dependencies (and maybe even a lockfile eventually) to my project in a way that is clear, data-oriented, and lives in the root of my project in a simple manifest... sue me twice!
3. This is a hobbyist project which I'm using as a vehicle for learning more about the Rust programming language.


# Installation
Two options:
1. Download your choice of release from this Github project and put it somewhere on your `$PATH`
2. Clone the repo and build it yourself. `cargo build` and put it somewhere on your `$PATH` 

# How to use
Bot uses a Botfile file to define dependencies. Right now `[deps]` is the only section. In this section, dependencies are defined by a key (string of "github-username/github-project-name") with a value of a release tag.

1. Create a `Botfile` file manually or use the command `bot init`
2. Add your dependencies to the `Botfile` file manually or use the command `bot add ${author/project} ${version}`
3. Run command `bot install`

# Private Repositories
Bot supports private GitHub repositories using Personal Access Tokens (PAT).

## Setup Authentication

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

# Example Botfile
```toml
[package]
name = "my-project"
version = "0.1.0"

[deps]
dialogic-godot/dialogic = "v2.0"
ramokz/phantom-camera = "v0.7.0"
```

# Lockfile
After running `bot install`, a `Botfile.lock` file will be generated. This lockfile:
- Records the exact versions of all installed dependencies
- Should be committed to version control for reproducible builds
- Is automatically updated on each install

# Recommended .gitignore
```
addons/          # Don't commit installed dependencies
.bot/            # Don't commit local cache (if you somehow have one in the project)
```

**Do commit:** `Botfile` and `Botfile.lock`

# Roadmap

## Completed
* ✓ Cleanup archives after they are unpacked - Now uses global cache at `~/.bot/cache`
* ✓ Develop out the `add` command - Fully implemented with validation and version updating
* ✓ Progress bars for downloads - Real-time download progress with ETA
* ✓ Add command to clear cache - `bot clean` removes all cached downloads
* ✓ Implement lockfiles - `Botfile.lock` tracks exact installed versions
* ✓ Improve error messaging - Clear, actionable error messages throughout
* ✓ Private repo support - Works with GitHub Personal Access Tokens

## In Progress / Planned
* Write an official and pretty manual
* Add dependency resolution and version conflict detection
* Support for other Git platforms (GitLab, Bitbucket)

Contributions are welcome, however I make no guarantees around my attentiveness and further development.
