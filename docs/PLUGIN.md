# Godotbot

Godot plugin and module loader, built to work with the Godotbot CLI tool. Simply load modules with the `Bot.file()` API and manage Botfiles through a visual editor.

## Installation
1. Run `bot init` in your Godot project
2. That's it.

## Module loader API

Given this example project structure:
```
res://
addons/
  |- godotbot/
  |- some-library/
    |- Botfile
    |- main.gd
    |- core.gd
    |- scenes/
      |- player.tscn
Botfile
src/
  |- core.gd
  |- my-module.gd
  |- utils.gd
  |- enemy.tscn
```
and given a `Botfile`:
```ini
[package]
name = "my-project"
version = "1.0.0"
entrypoint = "src/core.gd"
paths = [
  "src/utils.gd",
  "src/enemy.tscn"
]

[deps]
author/some-library = "v1.0.0"
```

Godotbot generates file paths available for access through its API:
- `my-project` → `src/core.gd`
- `my-project/src/utils` → `src/utils.gd`
- `my-project/enemy` → `src/enemy.tscn`

Path keys are derived from dir structures and filenames. Extensions are included only when needed to resolve ambiguity. Botfile paths override auto-discovered files.

Here's how you can load files from your required packages, given the example above:
```gdscript
# Runtime lookup
# Preloaded at compile time, so still very fast; hashmap lookup.
# Recommended approach
var SomeLib = Bot.file("some-library") # loads $PROJECT_ROOT/addons/some-library/main.gd

# Compile-time (zero runtime overhead)
# If you want to geek on maximum efficiency
const LibCore = Bot.FILES["some-library/core"] # loads $PROJECT_ROOT/addons/some-library/core.md

# Dynamic runtime loading via ResourceLoader
var Player = Bot.file("some-library/scenes/player", true) # loads $PROJECT_ROOT/addons/some-library/scenes/player.tscn

var MyMod = Bot.file("my-project/my-module")
```

Here's how you can load your project files, given the example above:
```gdscript
# Runtime lookup
# Preloaded at compile time, so still very fast; hashmap lookup.
# Recommended approach
var Core = Bot.file("my-project") # loads $PROJECT_ROOT/src/core.gd because it is specified as entrypoint in Botfile

# Compile-time (zero runtime overhead)
# If you want to geek on maximum efficiency
const MyLib = Bot.FILES["my-project/utils"] # loads $PROJECT_ROOT/src/utils.md

# Dynamic runtime loading via ResourceLoader
var Enemy = Bot.file("my-project/enemy", true)

var MyMod = Bot.file("my-project/my-module")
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

## Other notes
- Ctrl+B shortcut toggles dock visibility
