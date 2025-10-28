## Parser for INI-style Botfile configuration.
## Supports sections, key-value pairs, and JSON value parsing.
extends Object

## Parse Botfile into nested dictionary structure.
## Returns empty dict if file doesn't exist or cannot be opened.
## @param file_path: Path to Botfile to parse
## @return Dictionary with nested structure: {section: {key: value}}
static func parse(file_path: String) -> Dictionary:
	var result = {}
	if not FileAccess.file_exists(file_path):
		return result

	var file = FileAccess.open(file_path, FileAccess.READ)
	if not file:
		push_error("BotfileParser: Cannot open file: " + file_path)
		return result

	var current_section = ""

	while not file.eof_reached():
		var line = file.get_line().strip_edges()
		if line.is_empty() or line.begins_with("#") or line.begins_with(";"):
			continue

		if line.begins_with("[") and line.ends_with("]"):
			current_section = line.substr(1, line.length() - 2)
			if not result.has(current_section):
				result[current_section] = {}
			continue

		var equals_pos = line.find("=")
		if equals_pos > 0:
			var key = line.substr(0, equals_pos).strip_edges()
			var value_str = line.substr(equals_pos + 1).strip_edges()
			var value = _parse_value(value_str)

			if current_section.is_empty():
				result[key] = value
			else:
				if not result.has(current_section):
					result[current_section] = {}
				result[current_section][key] = value

	file.close()
	return result

static func _parse_value(value_str: String):
	# Handle JSON objects (arrays and objects)
	if value_str.begins_with("[") or value_str.begins_with("{"):
		var json = JSON.new()
		var error = json.parse(value_str)
		if error == OK:
			return json.get_data()
		else:
			push_warning("BotfileParser: Failed to parse JSON value: " + value_str)
			return value_str

	# Handle quoted strings
	if value_str.begins_with('"') and value_str.ends_with('"'):
		return value_str.substr(1, value_str.length() - 2)

	return value_str

## Get value from parsed Botfile data with default fallback.
## @param botfile_data: Parsed Botfile dictionary from parse()
## @param section: Section name to look in
## @param key: Key name to look up
## @param default: Default value to return if key not found
## @return Value from botfile_data or default
static func get_value(botfile_data: Dictionary, section: String, key: String, default = null):
	if botfile_data.has(section) and botfile_data[section].has(key):
		return botfile_data[section][key]
	return default

## Extract package name from [package] section. Returns empty string if not found.
## @param botfile_data: Parsed Botfile dictionary from parse()
## @return Package name or empty string
static func get_package_name(botfile_data: Dictionary) -> String:
	var name = get_value(botfile_data, "package", "name", "")
	if name is String:
		return name
	return ""

## Extract entrypoint from [package] section. Returns empty string if not found.
## @param botfile_data: Parsed Botfile dictionary from parse()
## @return Entrypoint path or empty string
static func get_entrypoint(botfile_data: Dictionary) -> String:
	var entrypoint = get_value(botfile_data, "package", "entrypoint", "")
	if entrypoint is String:
		return entrypoint
	return ""

## Extract paths array from [package] section. Returns empty array if not found.
## @param botfile_data: Parsed Botfile dictionary from parse()
## @return Array of path strings from [package] section
static func get_paths(botfile_data: Dictionary) -> Array:
	var paths = get_value(botfile_data, "package", "paths", [])
	if paths is Array:
		return paths
	return []

## Build mapping from paths array to full filesystem paths.
## Keys are derived from filename basenames.
## Supports both individual files and directory shortcuts (paths ending with "/").
## @param paths: Array of relative paths from Botfile
## @param base_dir: Addon root directory for path joining
## @return Dictionary mapping basenames (String) to full paths (String)
static func build_path_mapping(paths: Array, base_dir: String) -> Dictionary:
	var mapping = {}
	for path_str in paths:
		if path_str is String:
			var trimmed = path_str.strip_edges()
			if not trimmed.is_empty():
				# Check if this is a directory path (ends with /)
				if trimmed.ends_with("/"):
					_add_directory_to_mapping(trimmed, base_dir, mapping)
				else:
					# Individual file path
					var filename = trimmed.get_file()
					var basename = filename.get_basename()
					var full_path = base_dir.path_join(trimmed)
					if mapping.has(basename):
						push_warning("BotfileParser: Duplicate path mapping for '" + basename + "' in paths array")
					mapping[basename] = full_path
	return mapping

## Helper function to recursively add all files from a directory to the mapping,
## stripping the directory prefix from the keys.
## @param dir_prefix: Directory prefix to strip (e.g., "src/")
## @param base_dir: Base directory for resolving full paths
## @param mapping: Dictionary to add mappings to
static func _add_directory_to_mapping(dir_prefix: String, base_dir: String, mapping: Dictionary) -> void:
	var dir_path = base_dir.path_join(dir_prefix)

	if not DirAccess.dir_exists_absolute(dir_path):
		push_error("BotfileParser: Directory path in paths array does not exist: " + dir_path)
		return

	_scan_directory_recursive(dir_path, dir_prefix, base_dir, mapping)

## Recursively scan directory and add file mappings.
## Groups files by basename and adds extension when there are duplicates.
## @param current_dir: Current directory being scanned
## @param dir_prefix: Original directory prefix to strip from keys
## @param base_dir: Base directory for relative path calculation
## @param mapping: Dictionary to add mappings to
static func _scan_directory_recursive(current_dir: String, dir_prefix: String, base_dir: String, mapping: Dictionary) -> void:
	var dir = DirAccess.open(current_dir)
	if not dir:
		return

	dir.list_dir_begin()
	var entry_name = dir.get_next()

	var files_in_dir = []
	var subdirs = []

	while entry_name != "":
		# Skip hidden files and .godot directory
		if entry_name.begins_with(".") or entry_name == ".godot":
			entry_name = dir.get_next()
			continue

		var entry_path = current_dir.path_join(entry_name)

		if dir.current_is_dir():
			subdirs.append(entry_path)
		else:
			# Check if file is preloadable
			if _is_preloadable_file(entry_name):
				files_in_dir.append(entry_name)

		entry_name = dir.get_next()

	dir.list_dir_end()

	# Process files in current directory
	# Group by basename to detect duplicates
	var basename_to_files = {}
	for file_name in files_in_dir:
		var basename = file_name.get_basename()
		if not basename_to_files.has(basename):
			basename_to_files[basename] = []
		basename_to_files[basename].append(file_name)

	# Handle res:// specially since it already has trailing slashes
	var base_with_slash = base_dir
	if not base_with_slash.ends_with("/"):
		base_with_slash += "/"

	for basename in basename_to_files.keys():
		var file_names = basename_to_files[basename]

		for file_name in file_names:
			var full_path = current_dir.path_join(file_name)

			# Calculate the relative path from base_dir
			var relative_from_base = full_path
			if full_path.begins_with(base_with_slash):
				relative_from_base = full_path.substr(base_with_slash.length())

			# Strip the directory prefix to get the key
			var key = relative_from_base
			if relative_from_base.begins_with(dir_prefix):
				key = relative_from_base.substr(dir_prefix.length())

			# Remove extension for the key (but add it back if there are duplicates)
			var key_without_ext = key.get_basename()

			# If multiple files share the same basename, keep the extension
			if file_names.size() > 1:
				# Keep extension to disambiguate
				mapping[key_without_ext + "." + file_name.get_extension()] = full_path
			else:
				# Single file with this basename, strip extension
				mapping[key_without_ext] = full_path

	# Recursively process subdirectories
	for subdir in subdirs:
		_scan_directory_recursive(subdir, dir_prefix, base_dir, mapping)

## Check if a file has a preloadable extension.
## @param filename: File name to check
## @return true if file is preloadable
static func _is_preloadable_file(filename: String) -> bool:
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
		if filename.ends_with(ext):
			return true
	return false

