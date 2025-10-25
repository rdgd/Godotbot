# Godotbot

Complete integration for the Bot package manager in Godot. Provides both the `Bot.file()` API for loading addons and a visual editor interface for managing Botfiles and dependencies.

## Features

### Bot.file() API
- **Compile-time preloading** - Zero runtime overhead with `Bot.FILES[]` const access
- **Runtime loading** - Dictionary lookup with `Bot.file()`
- **Dynamic loading** - ResourceLoader fallback for special cases
- **Auto-generated registry** - Scans `res://addons/` and generates preload mappings
- **Botfile integration** - Override auto-discovery with explicit paths

### Editor UI
- **Visual Botfile editor** in dedicated dock panel
- **Auto-save** with 2s debounce
- **File watcher** (1s polling) for external Botfile changes
- **GitHub token management**
- **Cross-platform** - Windows/WSL path conversion
- **Keyboard shortcut** - Ctrl+B toggles dock visibility

## Installation

### Recommended
1. Install the Bot CLI: https://github.com/rdgd/bot
2. Run `bot init` in your Godot project
3. Enable "Godotbot" plugin in Project Settings → Plugins

### Manual
1. Copy `addons/godotbot/` to your Godot project
2. Enable "Godotbot" plugin in Project Settings → Plugins
3. Install Bot CLI separately

## Bot.file() API Usage

*Given the following project structure...*
```
res://
addons/
  godotbot/
    bot.gd
    bot_registry.gd  # Auto-generated
    plugin/...
  mylib/
    Botfile
    src/
      main.gd
      core.gd
    scenes/
      player.tscn
src/
  my-project.gd
  my-module.gd
```

You can load files like this:

```gdscript
# Compile time load, no runtime overhead
const MyLib = Bot.FILES["mylib"]           # addons/mylib/src/main.gd

# Runtime hash-map lookup (preloaded reference)
var Core = Bot.file("mylib/core")          # addons/mylib/src/core.gd

# Force dynamic load via ResourceLoader
var Player = Bot.file("mylib/player", true) # addons/mylib/scenes/player.tscn

# You can look up your own project files too
var MyMod = Bot.file("my-module")           # src/my-module.gd
```

### Utility Methods

```gdscript
Bot.list_files() -> Array            # All registered file paths
Bot.has_file(path) -> bool           # Check if file exists
Bot.get_file_path(path) -> String    # Get filesystem path
Bot.list_addon_files(name) -> Array  # Files for specific addon
```

## Path Resolution

### Entry Points

The plugin finds your addon's entry point by checking:

1. `entrypoint` in Botfile `[package]` section
2. `index.gd`, `index.tscn`, etc.
3. `main.gd`, `main.tscn`, etc.
4. `res://addons/mylib/mylib.gd` (addon name)

### Extension Handling

If you have files with the same basename but different extensions:

```
addons/mylib/
  utils.gd
  utils.tscn
```

You must specify the extension:
- `Bot.file("mylib/utils.gd")` → utils.gd
- `Bot.file("mylib/utils.tscn")` → utils.tscn
- `Bot.file("mylib/utils")` → ERROR: Ambiguous

Supported preloadable types: `.gd`, `.tscn`, `.tres`, `.res`, `.gdshader`, `.shader`, `.material`, `.mesh`

## Botfile Integration

Override auto-discovery by creating a `Botfile` in your addon root:

```ini
[package]
name = "my-addon"
version = "1.0.0"
entrypoint = "src/main.gd"
paths = [
  "src/core.gd",
  "src/utils.gd",
  "scenes/player.tscn"
]

[deps]
some-repo = "owner/repo@v1.0.0"
```

This generates file paths:
- `addon-name` → `src/main.gd`
- `addon-name/core` → `src/core.gd`
- `addon-name/utils` → `src/utils.gd`
- `addon-name/player` → `scenes/player.tscn`

Path keys are derived from filenames. Extensions are included only when needed to resolve ambiguity. Botfile paths override auto-discovered files.

See [BOTFILE_SPEC.md](BOTFILE_SPEC.md) for complete Botfile documentation.

## Editor UI Commands

| Command | Function | Requires Botfile |
|---------|----------|------------------|
| init | Create new Botfile | No |
| install | Install all dependencies | Yes |
| clean | Clear bot cache | Yes |
| add | Add dependency via CLI | Yes |
| config | Set/get GitHub token | No |

## How It Works

### Registry Generation

The plugin scans `res://addons/` on startup and generates `bot_registry.gd`, which contains:
- `FILES`: Dictionary of preloaded resources
- `FILE_PATHS`: Dictionary of filesystem paths

The registry regenerates automatically when addons change (checked every 2s via hash comparison).

**Performance:**
- Compile-time usage (`const name = Bot.FILES['lib']`) has zero runtime overhead
- Runtime usage (`var name = Bot.file('lib')`) performs a dictionary lookup
- Dynamic loading (`var name = Bot.file('lib', true)`) calls `ResourceLoader.load()`

### File Watching

- **Registry watcher**: 2s timer checks addon directory hash for changes
- **Botfile watcher**: 1s timer checks Botfile modification time
- **Auto-save**: Debounced 2s after last edit

## Architecture

### godotbot.gd
Plugin entry point. Handles:
- Registry generator initialization
- Dock registration in DOCK_SLOT_LEFT_UL
- Ctrl+B keyboard shortcut
- Dock visibility toggle
- Plugin lifecycle

### registry_generator.gd
Registry generation system. Handles:
- Scanning `res://addons/` for all addons
- Botfile parsing for explicit paths
- Auto-discovery of entry points
- Generating `bot_registry.gd` with preloaded mappings
- Filesystem change monitoring

### bot.gd
Public API for loading files:
- `Bot.file(path, dynamic)` - Load file by path
- `Bot.FILES` - Direct const access to registry
- `Bot.list_files()`, `Bot.has_file()`, etc.

### bot_dock.gd
Main dock UI controller:
- Auto-save with 2s debounce
- File watcher with 1s polling
- Bot executable discovery (Windows + PATH + WSL fallback)
- GitHub token management via `bot config`

### bot_dock.tscn
UI scene with panels:
- NoBotfilePanel: Init button when no Botfile
- BotfilePanel: Package metadata + dependencies editor
- ActionsPanel: Save/Install/Refresh/Clean buttons
- ConfigPanel: GitHub token management

## Windows/WSL Support

Windows execution order:
1. Search for bot.exe in:
   - `%USERPROFILE%\.local\bin\bot.exe`
   - `%LOCALAPPDATA%\Programs\bot\bot.exe`
   - `C:\Program Files\bot\bot.exe`
2. Run `where bot.exe` to check PATH
3. If native fails, convert path and execute via WSL

Path conversion: `C:\Users\foo\project` → `/mnt/c/Users/foo/project`

## Error Handling

- Bot binary not found: Error logged, plugin continues
- Botfile deleted: UI reverts to init panel
- Botfile externally modified: Auto-reloads with indicator
- Save failure: Shows red error indicator
- Command failures: Logged to Godot console with exit codes
- Missing addon entry points: Warning logged, addon skipped
- Ambiguous file extensions: Helpful error with suggestions

## Development Notes

- File watcher uses modification time comparison (not file system events)
- Auto-save timer restarts on every edit (debounce pattern)
- Dependency value edits tracked via metadata on LineEdit nodes
- Clean button runs `bot clean` - clears cache, not dependencies
- Token stored in bot's config, not in plugin or Botfile
- Registry generation happens on plugin load and on detected changes
