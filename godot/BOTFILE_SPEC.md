# Botfile Specification

INI-style configuration file for customizing addon file paths in Bot System.

## Format

```ini
[package]
entrypoint = "path/to/main.gd"
paths = ["path/to/file1.gd", "path/to/file2.tscn"]
```

## Sections

### [package]

Controls how addon is registered in Bot System.

**entrypoint** (String)
- Path to addon root file
- Relative to addon directory
- Used for `Bot.file("addon-name")`
- Overrides auto-discovery (index/main files)
- Must be preloadable file type

**paths** (Array of Strings)
- Additional files to register
- Relative to addon directory
- Basename becomes require path key
- Example: `"src/utils.gd"` → `addon-name/utils`
- Overrides auto-discovered files

## Value Types

### String
```ini
entrypoint = "src/main.gd"
entrypoint = src/main.gd  # Quotes optional
```

### Array (JSON)
```ini
paths = ["file1.gd", "dir/file2.tscn", "assets/icon.tres"]
```

### Comments
```ini
# Line comment
; Also a comment
```

## Examples

### Minimal - Entry Point Only
```ini
[package]
entrypoint = "src/main.gd"
```

Result:
- `addon-name` → `res://addons/addon-name/src/main.gd`

### With Custom Paths
```ini
[package]
entrypoint = "lib/core.gd"
paths = [
  "lib/utils.gd",
  "lib/config.tres",
  "scenes/player.tscn"
]
```

Result:
- `addon-name` → `res://addons/addon-name/lib/core.gd`
- `addon-name/utils` → `res://addons/addon-name/lib/utils.gd`
- `addon-name/config` → `res://addons/addon-name/lib/config.tres`
- `addon-name/player` → `res://addons/addon-name/scenes/player.tscn`

### Extension Disambiguation
```ini
[package]
paths = [
  "config.gd",
  "config.tres"
]
```

Result:
- `addon-name/config.gd` → `config.gd`
- `addon-name/config.tres` → `config.tres`

Without Botfile, both would cause ambiguity error.

## Path Resolution

1. **Key Generation**: Basename of file path
   - `src/utils.gd` → key: `utils`
   - `deep/path/to/file.tscn` → key: `file`

2. **Collision Handling**:
   - First occurrence wins
   - Warning logged for duplicates

3. **Extension Handling**:
   - Single file: Extension-agnostic (`utils`)
   - Multiple with same basename: Extension-specific (`utils.gd`, `utils.tscn`)

4. **Override Priority**:
   - Botfile paths override auto-discovered files
   - Warning logged when override occurs

## Validation

### Errors
- Non-existent paths
- Non-preloadable file types
- Path conflicts between Botfile entries

### Warnings
- Duplicate keys in paths array
- Botfile path overrides auto-discovered file

## Preloadable Types

- `.gd` - GDScript
- `.tscn` - Scene
- `.tres`, `.res` - Resource
- `.gdshader`, `.shader` - Shader
- `.material` - Material
- `.mesh` - Mesh

Non-preloadable types are rejected with error.

## Auto-Discovery Fallback

Without Botfile or if entrypoint not specified, Bot System searches:

1. `index.{ext}` in addon root
2. `main.{ext}` in addon root
3. `{addon-name}.{ext}` in addon root

All matching extensions tried in preloadable order.
