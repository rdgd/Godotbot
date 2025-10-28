## Path resolution for addon module discovery.
## Handles extension-agnostic file resolution and directory index detection.
extends Object

const PRELOADABLE_EXTENSIONS = [
	".gd",
	".tscn",
	".tres",
	".res",
	".gdshader",
	".material",
	".mesh",
	".shader",
	# Audio formats
	".wav",
	".ogg",
	".mp3",
	# Image formats
	".png",
	".jpg",
	".jpeg",
	".svg",
	".webp",
	".bmp",
	# Font formats
	".ttf",
	".otf",
	".woff",
	".woff2",
	# 3D model formats
	".glb",
	".gltf",
	".obj",
	".fbx",
]

## Result container for path resolution attempts.
class ResolutionResult:
	var success: bool = false
	var resolved_path: String = ""
	var error_message: String = ""
	var candidates: Array = []  ## Ambiguous matches if multiple files found

	func _init(p_success: bool = false, p_path: String = "", p_error: String = ""):
		success = p_success
		resolved_path = p_path
		error_message = p_error

## Resolve a path with extension fallback and directory index detection.
## Returns ResolutionResult with success status and resolved path or error info.
## @param base_path: Base directory path to search from
## @param relative_path: Optional relative path to append to base_path
## @return ResolutionResult with success flag, resolved path, or error information
static func resolve_path(base_path: String, relative_path: String = "") -> ResolutionResult:
	var search_path = base_path
	if not relative_path.is_empty():
		search_path = base_path.path_join(relative_path)

	if FileAccess.file_exists(search_path):
		return ResolutionResult.new(true, search_path)

	if DirAccess.dir_exists_absolute(search_path):
		return _resolve_directory_index(search_path)

	var candidates = _find_files_with_basename(search_path)

	var dir_with_index = _resolve_directory_index(search_path)
	if dir_with_index.success:
		candidates.append(dir_with_index.resolved_path)

	if candidates.is_empty():
		return ResolutionResult.new(false, "", "No file or directory found at: " + search_path)
	elif candidates.size() == 1:
		return ResolutionResult.new(true, candidates[0])
	else:
		var result = ResolutionResult.new(false, "", "Ambiguous path - multiple candidates found:")
		result.candidates = candidates
		return result

static func _find_files_with_basename(base_path: String) -> Array:
	var found_files = []
	for ext in PRELOADABLE_EXTENSIONS:
		var candidate = base_path + ext
		if FileAccess.file_exists(candidate):
			found_files.append(candidate)
	return found_files

static func _resolve_directory_index(dir_path: String) -> ResolutionResult:
	if not DirAccess.dir_exists_absolute(dir_path):
		return ResolutionResult.new(false, "", "Directory does not exist: " + dir_path)

	var candidates = []
	var index_path = dir_path.path_join("index")
	var index_files = _find_files_with_basename(index_path)
	candidates.append_array(index_files)

	if candidates.is_empty():
		var main_path = dir_path.path_join("main")
		var main_files = _find_files_with_basename(main_path)
		candidates.append_array(main_files)

	if candidates.is_empty():
		return ResolutionResult.new(false, "", "No index.* or main.* file found in directory: " + dir_path)
	elif candidates.size() == 1:
		return ResolutionResult.new(true, candidates[0])
	else:
		var result = ResolutionResult.new(false, "", "Ambiguous directory entry point - multiple index/main files found:")
		result.candidates = candidates
		return result

## Recursively scan directory and build module path mapping.
## Returns Dictionary mapping require paths to filesystem paths.
## @param base_dir: Addon root directory
## @param addon_name: Addon identifier for path prefixing
## @return Dictionary mapping require paths (String) to filesystem paths (String)
static func scan_directory(base_dir: String, addon_name: String) -> Dictionary:
	var path_map = {}
	var errors = []
	_scan_directory_recursive(base_dir, addon_name, "", path_map, errors)
	for error in errors:
		push_error("PathResolver: " + error)
	return path_map

static func _scan_directory_recursive(base_dir: String, addon_name: String, current_path: String, path_map: Dictionary, errors: Array) -> void:
	var full_dir_path = base_dir
	if not current_path.is_empty():
		full_dir_path = base_dir.path_join(current_path)
	
	var dir = DirAccess.open(full_dir_path)
	if not dir:
		return
	
	dir.list_dir_begin()
	var entry_name = dir.get_next()
	
	var files_in_dir = []
	var dirs_in_dir = []
	
	while entry_name != "":
		if entry_name.begins_with("."):
			entry_name = dir.get_next()
			continue
		
		if dir.current_is_dir():
			dirs_in_dir.append(entry_name)
		else:
			# Only consider preloadable files
			var is_preloadable = false
			for ext in PRELOADABLE_EXTENSIONS:
				if entry_name.ends_with(ext):
					is_preloadable = true
					break
			
			if is_preloadable:
				files_in_dir.append(entry_name)
		
		entry_name = dir.get_next()
	
	dir.list_dir_end()

	var basename_to_files = {}
	for file_name in files_in_dir:
		var basename = file_name.get_basename()
		if basename == "index" or basename == "main":
			continue
		if not basename_to_files.has(basename):
			basename_to_files[basename] = []
		basename_to_files[basename].append(file_name)

	for basename in basename_to_files.keys():
		var file_names = basename_to_files[basename]
		var base_require_path = addon_name
		if not current_path.is_empty():
			base_require_path = addon_name + "/" + current_path + "/" + basename
		else:
			base_require_path = addon_name + "/" + basename

		if file_names.size() == 1:
			var full_file_path = full_dir_path.path_join(file_names[0])
			path_map[base_require_path] = full_file_path
		else:
			for file_name in file_names:
				var full_file_path = full_dir_path.path_join(file_name)
				var ext = "." + file_name.get_extension()
				var require_path_with_ext = base_require_path + ext
				path_map[require_path_with_ext] = full_file_path

	var dir_require_path = addon_name
	if not current_path.is_empty():
		dir_require_path = addon_name + "/" + current_path

	var index_result = _resolve_directory_index(full_dir_path)
	if index_result.success:
		if path_map.has(dir_require_path):
			errors.append("Ambiguous path '" + dir_require_path + "': both file " + path_map[dir_require_path] + " and directory with index " + index_result.resolved_path)
		else:
			path_map[dir_require_path] = index_result.resolved_path
	elif index_result.candidates.size() > 0:
		errors.append(index_result.error_message + " " + str(index_result.candidates))

	for subdir_name in dirs_in_dir:
		var new_current_path = current_path
		if new_current_path.is_empty():
			new_current_path = subdir_name
		else:
			new_current_path = new_current_path + "/" + subdir_name
		_scan_directory_recursive(base_dir, addon_name, new_current_path, path_map, errors)

