# Godotbot

Godot plugin and module loader, built to work with the Godotbot CLI tool. Load addons with the `Bot.file()` API and manage Botfiles through a visual editor.

## Features

### Module loading 
- `Bot.file('library/name');` just like you're used to in other language ecosystems

### Editor UI
- Allows for management of Botfile visually
- Ctrl+B toggles dock visibility

## Installation
1. Run `bot init` in your Godot project
2. That's it.

## Module loader API

Given this example project structure:
```
res://
addons/
  godotbot/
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

Here's how you can load library and project files:
```gdscript
# Runtime lookup
# Preloaded at compile time, so still very fast; hashmap lookup.
# Recommended approach
var Core = Bot.file("mylib/core")

# Compile-time (zero runtime overhead)
# If you want to geek on maximum efficiency
const MyLib = Bot.FILES["mylib"]

# Dynamic runtime loading via ResourceLoader
var Player = Bot.file("mylib/player", true)

# Files from your project, too
var MyMod = Bot.file("my-module")
```

## Path Resolution

### Entry Points and Defaults

The plugin finds your addon's entry point by checking in order of precedence:

1. `entrypoint` in Botfile `[package]` section
2. Files named index: `index.gd`, `index.tscn`, etc.
3. Files named main: `main.gd`, `main.tscn`, etc.

### Extension Handling

If you have files with the same basename but different extensions:

```
addons/mylib/
  utils.gd
  utils.tscn
```

You must specify the extension:
- `Bot.file("mylib/utils.gd")` → OK 
- `Bot.file("mylib/utils.tscn")` → OK 
- `Bot.file("mylib/utils")` → ERROR: Ambiguous

Supported all preloadable types: `.gd`, `.tscn`, `.tres`, `.res`, `.gdshader`, `.shader`, `.material`, `.mesh`

## Botfile Integration

Override auto-discovery by creating a `Botfile` in your addon root, and specifying `paths = [...]` in the `[package]` section:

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
- `my-addon` → `src/index.gd` or `src/main.gd`
- `my-addon/core` → `src/core.gd`
- `my-addon/utils` → `src/utils.gd`
- `my-addon/player` → `scenes/player.tscn`

Path keys are derived from dir structures and filenames. Extensions are included only when needed to resolve ambiguity. Botfile paths override auto-discovered files.

## Editor UI Commands

| Command | Function | Requires Botfile |
|---------|----------|------------------|
| init | Create new Botfile | No |
| install | Install all dependencies | Yes |
| clean | Clear bot cache | Yes |
| add | Add dependency via CLI | Yes |
| config | Set/get GitHub token | No |

