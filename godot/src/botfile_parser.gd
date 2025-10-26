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
## @param paths: Array of relative paths from Botfile
## @param base_dir: Addon root directory for path joining
## @return Dictionary mapping basenames (String) to full paths (String)
static func build_path_mapping(paths: Array, base_dir: String) -> Dictionary:
	var mapping = {}
	for path_str in paths:
		if path_str is String:
			var trimmed = path_str.strip_edges()
			if not trimmed.is_empty():
				var filename = trimmed.get_file()
				var basename = filename.get_basename()
				var full_path = base_dir.path_join(trimmed)
				if mapping.has(basename):
					push_warning("BotfileParser: Duplicate path mapping for '" + basename + "' in paths array")
				mapping[basename] = full_path
	return mapping

