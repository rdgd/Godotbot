# Godotbot

GDScript module loader Godotbot CLI tool GUI interface.

`tl;dr` Simply load modules with the `Bot.file()` API!

## Installation
1. Run `bot init` in your Godot project
2. That's it, you can open Godot now.

## Module loader API

Given this example project structure:
```
res://
addons/
  |- godotbot/
  |- some-library/
    |- Botfile
    |- main.gd
    |- bananas.gd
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
- `some-library` -> `addons/some-library/main.gd`
- `some-library/bananas` -> `addons/some-library/bananas.gd`
- `some-library/scenes/player` -> `addons/some-library/scenes/player.tscn`

Path keys are derived from dir structures and filenames. Extensions are included only when needed to resolve ambiguity. Botfile paths override auto-discovered files.

Here's how you can load files from your required packages, given the example above:
```gdscript
# Runtime lookup
# Preloaded at compile time, so still very fast; hashmap lookup.
# Recommended approach
var SomeLib = Bot.file("some-library") # loads $PROJECT_ROOT/addons/some-library/main.gd

# Compile-time (zero runtime overhead)
# If you want to geek on maximum efficiency
const LibCore = Bot.FILES["some-library/bananas"] # loads $PROJECT_ROOT/addons/some-library/bananas.gd

# Dynamic runtime loading via ResourceLoader
var Player = Bot.file("some-library/scenes/player", true) # loads $PROJECT_ROOT/addons/some-library/scenes/player.tscn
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
utils.gd
utils.tscn
```

You must specify the extension:
- `Bot.file("my-project/utils.gd")` → OK 
- `Bot.file("my-project/utils.tscn")` → OK 
- `Bot.file("my-project/utils")` → ERROR: Ambiguous

Supported all preloadable types: `.gd`, `.tscn`, `.tres`, `.res`, `.gdshader`, `.shader`, `.material`, `.mesh`

## Other notes
- Ctrl+B shortcut toggles dock visibility
- For troubleshooting, you can look at the auto-generated `addons/godotbot/bot_registry.md` file to see the list of aliases the plugin has built, but don't change anything there.
