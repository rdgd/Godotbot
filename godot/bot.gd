class_name Bot
extends Object

## File loader for Godot addons with compile-time preloading and runtime fallback.
##
## Compile-time const (zero overhead):
##   const Module = Bot.FILES["addon-name"]
##   const File = Bot.FILES["addon-name/file"]
##
## Runtime (preloaded reference):
##   var module = Bot.file("addon-name")
##
## Runtime (dynamic ResourceLoader.load):
##   var runtime = Bot.file("addon-name", true)

const _registry = preload("res://addons/godotbot/bot_registry.gd")
const FILES = BotRegistry.FILES
const FILE_PATHS = BotRegistry.FILE_PATHS

## Load a file by path. Returns preloaded resource or null if not found.
## @param file_path: File identifier (e.g., "addon-name" or "addon/file")
## @param dynamic: If true, use ResourceLoader.load() instead of preloaded reference
## @return Loaded resource or null if not found
static func file(file_path: String, dynamic: bool = false):
	if dynamic:
		if BotRegistry.FILE_PATHS.has(file_path):
			var path = BotRegistry.FILE_PATHS[file_path]
			var loaded = ResourceLoader.load(path)
			if loaded:
				return loaded
			push_error("Bot: Failed to load file '" + file_path + "' from path: " + path)
			return null
		_print_file_not_found_error(file_path)
		return null

	if BotRegistry.FILES.has(file_path):
		return BotRegistry.FILES[file_path]
	_print_file_not_found_error(file_path)
	return null

## Returns array of all registered file paths.
## @return Array of String file paths
static func list_files() -> Array:
	return BotRegistry.FILES.keys()

## Check if a file path exists in the registry.
## @param file_path: File identifier to check
## @return true if file exists in registry
static func has_file(file_path: String) -> bool:
	return BotRegistry.FILES.has(file_path)

## Get filesystem path for a file. Returns empty string if not found.
## @param file_path: File identifier to look up
## @return Full filesystem path or empty string if not found
static func get_file_path(file_path: String) -> String:
	if BotRegistry.FILE_PATHS.has(file_path):
		return BotRegistry.FILE_PATHS[file_path]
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
