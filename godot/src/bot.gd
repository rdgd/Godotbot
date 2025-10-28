class_name Bot
extends Object

## File loader for Godot addons with compile-time preloading and runtime fallback.
##
## Class-level usage (works with project files):
##   var module = Bot.file("addon-name")
##
## @onready usage:
##   @onready var module = Bot.file("addon-name")
##
## Runtime dynamic loading:
##   var runtime = Bot.file("addon-name", true)

# Registry populated at plugin initialization - DO NOT ACCESS BEFORE READY
static var _FILES: Dictionary = {}
static var _FILE_PATHS: Dictionary = {}

## Internal: Called by plugin to populate registry with preloaded resources
static func _set_registry(files: Dictionary, paths: Dictionary) -> void:
	_FILES = files
	_FILE_PATHS = paths

## Load a file by path. Returns preloaded resource or null if not found.
## @param file_path: File identifier (e.g., "addon-name" or "addon/file")
## @param dynamic: If true, use ResourceLoader.load() instead of preloaded reference
## @return Loaded resource or null if not found
static func file(file_path: String, dynamic: bool = false):
	# Lazy initialization: load registry if not yet populated
	if _FILES.is_empty() and _FILE_PATHS.is_empty():
		_lazy_load_registry()

	# Try exact path first
	if not dynamic and _FILES.has(file_path):
		return _FILES[file_path]

	if _FILE_PATHS.has(file_path):
		var path = _FILE_PATHS[file_path]
		var loaded = ResourceLoader.load(path)
		if loaded:
			return loaded
		push_error("Bot: Failed to load file '" + file_path + "' from path: " + path)
		return null

	# If not found and path has extension, try without extension
	if "." in file_path.get_file():
		var without_ext = file_path.get_basename()
		if not dynamic and _FILES.has(without_ext):
			return _FILES[without_ext]
		if _FILE_PATHS.has(without_ext):
			var path = _FILE_PATHS[without_ext]
			var loaded = ResourceLoader.load(path)
			if loaded:
				return loaded

	_print_file_not_found_error(file_path)
	return null

## Internal: Lazy load registry if plugin hasn't initialized yet
static func _lazy_load_registry() -> void:
	var loader_path = "res://addons/godotbot/bot_registry_loader.gd"
	var loader = load(loader_path)
	if loader:
		_FILES = loader.get_files()
		_FILE_PATHS = loader.get_file_paths()

## Returns array of all registered file paths.
## @return Array of String file paths
static func list_files() -> Array:
	return _FILE_PATHS.keys()

## Check if a file path exists in the registry.
## @param file_path: File identifier to check
## @return true if file exists in registry
static func has_file(file_path: String) -> bool:
	return _FILE_PATHS.has(file_path)

## Get filesystem path for a file. Returns empty string if not found.
## @param file_path: File identifier to look up
## @return Full filesystem path or empty string if not found
static func get_file_path(file_path: String) -> String:
	if _FILE_PATHS.has(file_path):
		return _FILE_PATHS[file_path]
	return ""

## Returns array of all file paths belonging to an addon.
## @param addon_name: Addon identifier (e.g., "mylib")
## @return Array of String file paths for the addon
static func list_addon_files(addon_name: String) -> Array:
	var addon_files = []
	for file_path in list_files():
		if file_path == addon_name or file_path.begins_with(addon_name + "/"):
			addon_files.append(file_path)
	return addon_files

static func _print_file_not_found_error(file_path: String) -> void:
	push_error("Bot: File '" + file_path + "' not found in registry")

	var all_files = list_files()
	var ambiguous_candidates = []
	for available_path in all_files:
		if available_path.begins_with(file_path + "."):
			ambiguous_candidates.append(available_path)

	if ambiguous_candidates.size() > 0:
		push_error("  Ambiguous path - multiple files found with different extensions:")
		push_error("  Please specify the extension explicitly:")
		for candidate in ambiguous_candidates:
			push_error("    - Bot.file(\"" + candidate + "\")")
		return

	var suggestions = []
	for available_path in all_files:
		if available_path.similarity(file_path) > 0.5:
			suggestions.append(available_path)
		elif file_path in available_path:
			suggestions.append(available_path)

	if suggestions.size() > 0:
		push_error("  Did you mean one of these?")
		for suggestion in suggestions:
			push_error("    - " + suggestion)

	if not "/" in file_path:
		var addon_files = list_addon_files(file_path)
		if addon_files.size() > 0:
			push_error("  The addon '" + file_path + "' exists but has no root entry point.")
			push_error("  Available paths in this addon:")
			for addon_file in addon_files:
				push_error("    - " + addon_file)
