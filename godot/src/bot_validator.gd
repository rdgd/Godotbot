@tool
extends RefCounted

## Static analyzer for Bot.file() calls
## Validates file paths at editor-time and reports errors

## Pattern to match Bot.file() calls
const BOT_FILE_PATTERN = r'Bot\.file\s*\(\s*"([^"]+)"\s*[,\)]'

## Scan a script for Bot.file() calls and validate paths
## Returns array of validation errors
static func validate_script(script_path: String) -> Array:
	var errors = []
	var file = FileAccess.open(script_path, FileAccess.READ)

	if not file:
		return errors

	var content = file.get_as_text()
	file.close()

	var regex = RegEx.new()
	regex.compile(BOT_FILE_PATTERN)

	var line_number = 1
	var lines = content.split("\n")

	# Load Bot class to get registry
	var BotClass = load("res://addons/godotbot/bot.gd")
	if not BotClass:
		# If Bot.gd can't be loaded (e.g., being regenerated), skip validation
		return errors

	var valid_files = {}
	# Access the _FILES constant if available (copy keys to avoid read-only issues)
	if "_FILES" in BotClass:
		var files_dict = BotClass._FILES
		if files_dict != null:
			# Create a copy of keys array to avoid read-only issues
			var keys_array = Array(files_dict.keys())
			for path in keys_array:
				valid_files[path] = true
	# Also check _FILE_PATHS since files might only be there
	if "_FILE_PATHS" in BotClass:
		var paths_dict = BotClass._FILE_PATHS
		if paths_dict != null:
			# Create a copy of keys array to avoid read-only issues
			var keys_array = Array(paths_dict.keys())
			for path in keys_array:
				valid_files[path] = true

	for line in lines:
		var matches = regex.search_all(line)
		for match in matches:
			var file_path = match.get_string(1)
			if not valid_files.has(file_path):
				errors.append({
					"line": line_number,
					"path": file_path,
					"message": "Bot: File '%s' not found in registry" % file_path,
					"suggestions": _get_suggestions(file_path)
				})
		line_number += 1

	return errors

## Get suggestions for invalid path
static func _get_suggestions(file_path: String) -> Array:
	var suggestions = []
	var BotClass = load("res://addons/godotbot/bot.gd")
	if not BotClass:
		return suggestions

	var all_files = []
	if "_FILE_PATHS" in BotClass:
		var paths_dict = BotClass._FILE_PATHS
		if paths_dict != null:
			# Create a copy of keys array to avoid read-only issues
			all_files = Array(paths_dict.keys())

	for available_path in all_files:
		if available_path.similarity(file_path) > 0.5:
			suggestions.append(available_path)
		elif file_path in available_path:
			suggestions.append(available_path)

	suggestions.sort_custom(func(a, b): return a.similarity(file_path) > b.similarity(file_path))

	if suggestions.size() > 5:
		suggestions.resize(5)

	return suggestions

## Validate all scripts in a directory
static func validate_directory(dir_path: String) -> Dictionary:
	var all_errors = {}
	var dir = DirAccess.open(dir_path)

	if not dir:
		return all_errors

	_scan_directory_recursive(dir_path, all_errors)
	return all_errors

static func _scan_directory_recursive(path: String, errors: Dictionary) -> void:
	var dir = DirAccess.open(path)
	if not dir:
		return

	dir.list_dir_begin()
	var file_name = dir.get_next()

	while file_name != "":
		if dir.current_is_dir():
			if not file_name.begins_with(".") and file_name != "addons":
				_scan_directory_recursive(path.path_join(file_name), errors)
		elif file_name.ends_with(".gd"):
			var script_path = path.path_join(file_name)
			var script_errors = validate_script(script_path)
			if script_errors.size() > 0:
				errors[script_path] = script_errors

		file_name = dir.get_next()

	dir.list_dir_end()
