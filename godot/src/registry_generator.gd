## Registry generator for Bot System.
## Scans res://addons/ and generates bot_registry.gd with preloaded files.
## Monitors filesystem changes via hash-based polling (2s interval).
extends RefCounted

const PROJECT_ROOT = "res://"
const ADDONS_PATH = PROJECT_ROOT + "addons/"
const ROOT_BOTFILE_PATH = PROJECT_ROOT + "Botfile"
const BOT_PATH = ADDONS_PATH + "godotbot/bot.gd"
const REGISTRY_PATH = ADDONS_PATH + "godotbot/bot_registry.gd"
const BotfileParser = preload("res://addons/godotbot/botfile_parser.gd")
const PathResolver = preload("res://addons/godotbot/path_resolver.gd")
const BotValidator = preload("bot_validator.gd")
const EXCLUDED_DIRS = [
	"addons",
	".git",
	".godot",
	".import",
	"build",
	"dist",
	"node_modules",
]

var last_scan_hash: int = 0  ## Hash of addon directory state for change detection
var plugin: EditorPlugin  ## Reference to parent plugin for editor interface access
var filesystem: EditorFileSystem  ## Reference to editor filesystem for change detection
var debounce_timer: Timer  ## Debounce timer to prevent excessive regenerations

func initialize(editor_plugin: EditorPlugin) -> void:
	plugin = editor_plugin
	generate_registry()

	# Use EditorFileSystem signals for instant change detection
	filesystem = plugin.get_editor_interface().get_resource_filesystem()
	if filesystem:
		filesystem.filesystem_changed.connect(_on_filesystem_changed)
		filesystem.resources_reload.connect(_on_resources_reload)

	# Create debounce timer to wait for file operations to settle
	debounce_timer = Timer.new()
	debounce_timer.wait_time = 0.3  # 300ms debounce
	debounce_timer.one_shot = true
	debounce_timer.timeout.connect(_on_debounce_timeout)
	plugin.add_child(debounce_timer)

func cleanup() -> void:
	if filesystem:
		if filesystem.filesystem_changed.is_connected(_on_filesystem_changed):
			filesystem.filesystem_changed.disconnect(_on_filesystem_changed)
		if filesystem.resources_reload.is_connected(_on_resources_reload):
			filesystem.resources_reload.disconnect(_on_resources_reload)
		filesystem = null

	if debounce_timer:
		debounce_timer.queue_free()
		debounce_timer = null

## Manually trigger registry regeneration (useful for debugging)
func force_regenerate() -> void:
	print("Bot file loader: Forcing registry regeneration...")
	generate_registry()
	last_scan_hash = _calculate_addons_hash()
	print("Bot file loader: Registry regenerated")

func _on_filesystem_changed() -> void:
	_schedule_regeneration()

func _on_resources_reload(_resources: PackedStringArray) -> void:
	_schedule_regeneration()

func _schedule_regeneration() -> void:
	# Restart the debounce timer - only regenerate after changes settle
	if debounce_timer:
		debounce_timer.start()

func _on_debounce_timeout() -> void:
	var current_hash = _calculate_addons_hash()
	if current_hash != last_scan_hash:
		generate_registry()
		# Validate after regeneration (validator now handles if Bot.gd isn't ready)
		if Engine.is_editor_hint() and plugin:
			_validate_bot_file_calls()

func _calculate_addons_hash() -> int:
	var hash_value = 0

	# Track root Botfile
	if FileAccess.file_exists(ROOT_BOTFILE_PATH):
		var modified_time = FileAccess.get_modified_time(ROOT_BOTFILE_PATH)
		hash_value += int(modified_time)

	# Track addon files
	var addons_dir = DirAccess.open(ADDONS_PATH)
	if addons_dir:
		addons_dir.list_dir_begin()
		var file_name = addons_dir.get_next()
		while file_name != "":
			if addons_dir.current_is_dir() and not file_name.begins_with("."):
				hash_value += file_name.hash()
				var addon_path = ADDONS_PATH + file_name

				var botfile_path = addon_path + "/Botfile"
				if FileAccess.file_exists(botfile_path):
					var modified_time = FileAccess.get_modified_time(botfile_path)
					hash_value += int(modified_time)

				# Include both file path AND modification time in hash
				var file_paths = _get_preloadable_file_paths(addon_path)
				for file_path in file_paths:
					hash_value += file_path.hash()
					var full_path = addon_path.path_join(file_path)
					if FileAccess.file_exists(full_path):
						var mod_time = FileAccess.get_modified_time(full_path)
						hash_value += int(mod_time)
			file_name = addons_dir.get_next()
		addons_dir.list_dir_end()

	# Track project files (if root Botfile exists with package name)
	if FileAccess.file_exists(ROOT_BOTFILE_PATH):
		var botfile_data = BotfileParser.parse(ROOT_BOTFILE_PATH)
		var project_name = BotfileParser.get_package_name(botfile_data)
		if not project_name.is_empty():
			var project_files = PathResolver.scan_directory(PROJECT_ROOT, project_name)
			for require_path in project_files.keys():
				hash_value += require_path.hash()
				var full_path = project_files[require_path]
				if FileAccess.file_exists(full_path):
					var mod_time = FileAccess.get_modified_time(full_path)
					hash_value += int(mod_time)

	return hash_value

func _is_preloadable_file(file_path: String) -> bool:
	return file_path.ends_with(".gd") or \
	       file_path.ends_with(".tscn") or \
	       file_path.ends_with(".tres") or \
	       file_path.ends_with(".res") or \
	       file_path.ends_with(".gdshader") or \
	       file_path.ends_with(".material") or \
	       file_path.ends_with(".mesh") or \
	       file_path.ends_with(".shader")

func _get_preloadable_file_paths(dir_path: String, relative_path: String = "") -> Array:
	var file_paths = []
	var dir = DirAccess.open(dir_path)
	if not dir:
		return file_paths

	dir.list_dir_begin()
	var entry_name = dir.get_next()
	while entry_name != "":
		if entry_name.begins_with("."):
			entry_name = dir.get_next()
			continue

		var current_relative = entry_name if relative_path.is_empty() else relative_path + "/" + entry_name

		if dir.current_is_dir():
			var subdir_paths = _get_preloadable_file_paths(dir_path.path_join(entry_name), current_relative)
			file_paths.append_array(subdir_paths)
		else:
			if _is_preloadable_file(entry_name):
				file_paths.append(current_relative)

		entry_name = dir.get_next()
	dir.list_dir_end()
	return file_paths

## Generate bot.gd registry by scanning all addons and project files.
## @return void - writes registry dictionaries to bot.gd
func generate_registry() -> void:
	var all_paths = {}
	var addons_dir = DirAccess.open(ADDONS_PATH)

	if not addons_dir:
		push_error("Bot System: Cannot open addons directory")
		return

	addons_dir.list_dir_begin()
	var dir_name = addons_dir.get_next()

	while dir_name != "":
		if addons_dir.current_is_dir() and not dir_name.begins_with("."):
			var addon_path = ADDONS_PATH + dir_name
			_process_addon(dir_name, addon_path, all_paths)
		dir_name = addons_dir.get_next()

	addons_dir.list_dir_end()

	_process_project_files(all_paths)

	_write_bot_file(all_paths)
	last_scan_hash = _calculate_addons_hash()

func _process_addon(addon_name: String, addon_path: String, all_paths: Dictionary) -> void:
	var botfile_path = addon_path.path_join("Botfile")
	var botfile_data = {}

	if FileAccess.file_exists(botfile_path):
		botfile_data = BotfileParser.parse(botfile_path)

	var root_entry = _resolve_addon_entrypoint(addon_name, addon_path, botfile_data)
	if root_entry != "":
		all_paths[addon_name] = root_entry

	if not botfile_data.is_empty():
		var paths_array = BotfileParser.get_paths(botfile_data)
		if paths_array.size() > 0:
			var path_mapping = BotfileParser.build_path_mapping(paths_array, addon_path)

			for key in path_mapping.keys():
				var file_path = path_mapping[key]
				var require_path = addon_name + "/" + key

				if not _is_preloadable_file(file_path):
					push_warning("Bot System: Skipping non-preloadable file type in Botfile: " + file_path)
					continue

				if all_paths.has(require_path):
					push_error("Bot System: Botfile path conflict for '" + require_path + "': " + all_paths[require_path] + " vs " + file_path)
				else:
					if FileAccess.file_exists(file_path):
						all_paths[require_path] = file_path
					else:
						push_error("Bot System: Botfile references non-existent path: " + file_path)

	var scanned_paths = PathResolver.scan_directory(addon_path, addon_name)

	for require_path in scanned_paths.keys():
		if all_paths.has(require_path):
			if botfile_data.is_empty():
				push_error("Bot file loader: Path conflict for '" + require_path + "'")
		else:
			all_paths[require_path] = scanned_paths[require_path]

func _process_project_files(all_paths: Dictionary) -> void:
	if not FileAccess.file_exists(ROOT_BOTFILE_PATH):
		return

	var botfile_data = BotfileParser.parse(ROOT_BOTFILE_PATH)
	var project_name = BotfileParser.get_package_name(botfile_data)

	if project_name.is_empty():
		push_warning("Bot System: Root Botfile exists but no package name found. Project files will not be registered.")
		return

	var project_files = {}
	var paths_array = BotfileParser.get_paths(botfile_data)

	if paths_array.size() > 0:
		var path_mapping = BotfileParser.build_path_mapping(paths_array, PROJECT_ROOT)
		for key in path_mapping.keys():
			var file_path = path_mapping[key]
			if not _is_preloadable_file(file_path):
				push_warning("Bot System: Skipping non-preloadable file type in project Botfile paths: " + file_path)
				continue
			if FileAccess.file_exists(file_path):
				project_files[key] = file_path
			else:
				push_error("Bot System: Project Botfile references non-existent path: " + file_path)

	# Use PathResolver for project files to get index file resolution
	var scanned_paths = PathResolver.scan_directory(PROJECT_ROOT, project_name)

	# Filter out addon paths - we only want project files here, not fully-qualified addon paths
	for require_path in scanned_paths.keys():
		# Skip paths that point to addons directory (e.g., "do-it/addons/gdfn")
		# Addons are already registered with their shorthand names
		if "/addons/" in scanned_paths[require_path]:
			continue
		if not all_paths.has(require_path):
			all_paths[require_path] = scanned_paths[require_path]

	# Add Botfile-specified project files
	for relative_path in project_files.keys():
		var full_path = project_files[relative_path]
		var qualified_path = project_name + "/" + relative_path

		# Botfile takes precedence over auto-discovered files
		all_paths[qualified_path] = full_path

func _resolve_addon_entrypoint(addon_name: String, addon_path: String, botfile_data: Dictionary) -> String:
	if not botfile_data.is_empty():
		var entrypoint = BotfileParser.get_entrypoint(botfile_data)
		if not entrypoint.is_empty():
			var full_path = addon_path.path_join(entrypoint)
			if FileAccess.file_exists(full_path):
				if _is_preloadable_file(full_path):
					return full_path
				else:
					push_error("Bot file loader: Botfile entrypoint is not a preloadable file type: " + full_path)
			else:
				push_error("Bot file loader: Botfile entrypoint does not exist: " + full_path)

	var result = PathResolver.resolve_path(addon_path)

	if result.success:
		if _is_preloadable_file(result.resolved_path):
			return result.resolved_path
		else:
			push_warning("Bot file loader: Resolved entrypoint is not a preloadable file type: " + result.resolved_path)
			return ""
	elif result.candidates.size() > 0:
		push_error("Bot file loader: " + result.error_message)
		for candidate in result.candidates:
			push_error("  - " + candidate)
		return ""

	return ""

func _write_bot_file(all_paths: Dictionary) -> void:
	# Read the template bot.gd
	var template = FileAccess.open(BOT_PATH, FileAccess.READ)
	if not template:
		push_error("Bot file loader: Cannot read bot.gd template")
		return

	var template_content = template.get_as_text()
	template.close()

	# Exclude Bot files to prevent circular dependencies
	var excluded_files = [
		"res://addons/godotbot/bot.gd",
		"res://addons/godotbot/bot_registry.gd",
		"res://bot.gd",
		"res://bot_registry.gd"
	]

	var filtered_paths = {}
	for require_path in all_paths.keys():
		var file_path = all_paths[require_path]
		if not excluded_files.has(file_path):
			filtered_paths[require_path] = file_path

	var sorted_paths = filtered_paths.keys()
	sorted_paths.sort()

	# Generate FILES dictionary
	var files_lines = []
	for require_path in sorted_paths:
		var file_path = filtered_paths[require_path]
		# Only preload addon files, excluding godotbot itself to prevent circular deps
		if not file_path.begins_with("res://addons/"):
			continue
		if file_path.begins_with("res://addons/godotbot/"):
			continue
		var escaped_path = file_path.replace("\"", "\\\"")
		files_lines.append("\t\"" + require_path + "\": preload(\"" + escaped_path + "\"),")

	# Generate FILE_PATHS dictionary
	var paths_lines = []
	for require_path in sorted_paths:
		var file_path = filtered_paths[require_path]
		var escaped_path = file_path.replace("\"", "\\\"")
		paths_lines.append("\t\"" + require_path + "\": \"" + escaped_path + "\",")

	# Build the dictionaries section
	var dict_section = "# Auto-generated dictionaries - DO NOT EDIT MANUALLY\n\n"
	dict_section += "const _FILES = {\n"
	dict_section += "\n".join(files_lines)
	if files_lines.size() > 0:
		dict_section += "\n"
	dict_section += "}\n\n"
	dict_section += "const _FILE_PATHS = {\n"
	dict_section += "\n".join(paths_lines)
	if paths_lines.size() > 0:
		dict_section += "\n"
	dict_section += "}\n"

	# Replace the auto-generated section
	var marker_start = "# Auto-generated dictionaries - DO NOT EDIT MANUALLY"
	var start_pos = template_content.find(marker_start)

	if start_pos == -1:
		push_error("Bot file loader: Cannot find auto-generated marker in bot.gd")
		return

	# Find where the generated section ends (before the first ## comment or static func)
	var end_marker = "\n##"
	var end_pos = template_content.find(end_marker, start_pos)
	if end_pos == -1:
		end_marker = "\nstatic func"
		end_pos = template_content.find(end_marker, start_pos)

	if end_pos == -1:
		push_error("Bot file loader: Cannot find end of auto-generated section in bot.gd")
		return

	# Build new content
	var new_content = template_content.substr(0, start_pos) + dict_section + "\n" + template_content.substr(end_pos + 1)

	# Write back to bot.gd
	var output = FileAccess.open(BOT_PATH, FileAccess.WRITE)
	if not output:
		push_error("Bot file loader: Cannot write bot.gd")
		return

	output.store_string(new_content)
	output.close()

	# Godot automatically detects file changes and rescans
	# Manual scan() is not needed and causes duplicate import dialogs

func _validate_bot_file_calls() -> void:
	var all_errors = BotValidator.validate_directory("res://")
	if all_errors.size() == 0: return

	var error_count = 0
	for script_path in all_errors.keys():
		var errors = all_errors[script_path]
		for error in errors:
			error_count += 1
			push_error("Bot validation: %s:%d - %s" % [script_path, error.line, error.message])
			if error.suggestions.size() > 0:
				push_error("Did you mean: %s" % ", ".join(error.suggestions))

	push_warning("Bot validation: Found %d invalid Bot.file() call(s) in %d file(s)" % [error_count, all_errors.size()])

