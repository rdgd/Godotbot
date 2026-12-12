## Registry generator for Bot System.
## Scans res://addons/ and generates bot_registry.gd with preloaded files.
## Monitors filesystem changes via hash-based polling (2s interval).
extends RefCounted

const PROJECT_ROOT = "res://"
const ADDONS_PATH = PROJECT_ROOT + "addons/"
const ROOT_BOTFILE_PATH = PROJECT_ROOT + "Botfile"
const REGISTRY_LOADER_PATH = ADDONS_PATH + "godotbot/bot_registry_loader.gd"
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
		# Reload Bot registry after regeneration
		if Engine.is_editor_hint() and plugin and plugin.has_method("_reload_bot_registry"):
			plugin._reload_bot_registry()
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
	var preloadable_extensions = [
		".gd", ".tscn", ".tres", ".res", ".gdshader", ".material", ".mesh", ".shader",
		# Audio formats
		".wav", ".ogg", ".mp3",
		# Image formats
		".png", ".jpg", ".jpeg", ".svg", ".webp", ".bmp",
		# Font formats
		".ttf", ".otf", ".woff", ".woff2",
		# 3D model formats
		".glb", ".gltf", ".obj", ".fbx",
	]
	for ext in preloadable_extensions:
		if file_path.ends_with(ext):
			return true
	return false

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

	_write_registry_loader(all_paths)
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
			if botfile_data.is_empty() and all_paths[require_path] != scanned_paths[require_path]:
				push_error("Bot file loader: Path conflict for '" + require_path + "': " + all_paths[require_path] + " vs " + scanned_paths[require_path])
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

	# Add Botfile-specified project files first (these take precedence)
	for relative_path in project_files.keys():
		var full_path = project_files[relative_path]
		var qualified_path = project_name + "/" + relative_path
		all_paths[qualified_path] = full_path

	# Auto-scan the entire project for other files
	var scanned_paths = PathResolver.scan_directory(PROJECT_ROOT, project_name)

	# Filter out addon paths and paths already covered by Botfile paths
	for require_path in scanned_paths.keys():
		var file_path = scanned_paths[require_path]

		# Skip paths that point to addons directory
		if "/addons/" in file_path:
			continue

		# Skip files that are in directories covered by Botfile paths
		# (those were already added with stripped prefixes)
		var is_in_botfile_path = false
		for botfile_path in paths_array:
			if botfile_path is String and botfile_path.ends_with("/"):
				var dir_to_check = PROJECT_ROOT.path_join(botfile_path.trim_suffix("/"))
				if file_path.begins_with(dir_to_check):
					is_in_botfile_path = true
					break

		# If not already covered, add with full path
		if not is_in_botfile_path and not all_paths.has(require_path):
			all_paths[require_path] = file_path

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

func _write_registry_loader(all_paths: Dictionary) -> void:
	# Exclude Bot files to prevent circular dependencies
	var excluded_files = [
		"res://addons/godotbot/bot.gd",
		"res://addons/godotbot/bot_registry_loader.gd",
		"res://bot.gd",
	]

	var filtered_paths = {}
	for require_path in all_paths.keys():
		var file_path = all_paths[require_path]
		if not excluded_files.has(file_path):
			filtered_paths[require_path] = file_path

	var sorted_paths = filtered_paths.keys()
	sorted_paths.sort()

	# Generate FILES dictionary (preload ONLY addon files, not project files)
	# Project files have dependencies that may not be available at preload time
	var files_lines = []
	for require_path in sorted_paths:
		var file_path = filtered_paths[require_path]
		# Skip godotbot's own files to avoid circular deps
		if file_path.begins_with("res://addons/godotbot/"):
			continue
		# Only preload files from addons directory (not project files)
		if file_path.begins_with("res://addons/"):
			var escaped_path = file_path.replace("\"", "\\\"")
			files_lines.append("\t\t\"" + require_path + "\": preload(\"" + escaped_path + "\"),")

	# Generate FILE_PATHS dictionary (all files - both addons and project)
	var paths_lines = []
	for require_path in sorted_paths:
		var file_path = filtered_paths[require_path]
		var escaped_path = file_path.replace("\"", "\\\"")
		paths_lines.append("\t\t\"" + require_path + "\": \"" + escaped_path + "\",")

	# Build the loader file
	var content = "# Auto-generated by Bot System - DO NOT EDIT MANUALLY\n"
	content += "# This file is loaded by the plugin to populate Bot._FILES and Bot._FILE_PATHS\n"
	content += "extends RefCounted\n\n"

	content += "static func get_files() -> Dictionary:\n"
	content += "\treturn {\n"
	content += "\n".join(files_lines)
	if files_lines.size() > 0:
		content += "\n"
	content += "\t}\n\n"

	content += "static func get_file_paths() -> Dictionary:\n"
	content += "\treturn {\n"
	content += "\n".join(paths_lines)
	if paths_lines.size() > 0:
		content += "\n"
	content += "\t}\n"

	# Write the loader file
	var output = FileAccess.open(REGISTRY_LOADER_PATH, FileAccess.WRITE)
	if not output:
		push_error("Bot file loader: Cannot write registry loader")
		return

	output.store_string(content)
	output.close()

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

