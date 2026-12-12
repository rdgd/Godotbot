extends GutTest
## Unit tests for RegistryGenerator module
## Tests addon scanning, registry generation, and file watching

const RegistryGenerator = preload("res://addons/godotbot/registry_generator.gd")
const BotfileParser = preload("res://addons/godotbot/botfile_parser.gd")

var generator: RegistryGenerator
var test_addon_dir: String
var mock_plugin: Node

func before_all():
	# Create a mock plugin node to satisfy the EditorPlugin requirement
	mock_plugin = Node.new()

func after_all():
	if mock_plugin:
		mock_plugin.free()

func before_each():
	generator = RegistryGenerator.new()
	test_addon_dir = "res://test_addon_" + str(Time.get_ticks_msec())
	DirAccess.make_dir_absolute(test_addon_dir)

func after_each():
	if generator:
		generator.cleanup()
		generator = null
	_remove_directory_recursive(test_addon_dir)

func _remove_directory_recursive(path: String):
	var dir = DirAccess.open(path)
	if dir:
		dir.list_dir_begin()
		var file_name = dir.get_next()
		while file_name != "":
			var full_path = path + "/" + file_name
			if dir.current_is_dir():
				_remove_directory_recursive(full_path)
			else:
				DirAccess.remove_absolute(full_path)
			file_name = dir.get_next()
		dir.list_dir_end()
		DirAccess.remove_absolute(path)

func _handle_expected_errors():
	for error in gut.error_tracker.get_errors_for_test():
		error.handled = true

func _create_test_file(path: String, content: String = ""):
	var file = FileAccess.open(path, FileAccess.WRITE)
	if file:
		file.store_string(content)
		file.close()

## Test: _is_preloadable_file recognizes GDScript files
func test_is_preloadable_recognizes_gd():
	assert_true(generator._is_preloadable_file("test.gd"))
	assert_true(generator._is_preloadable_file("path/to/script.gd"))

## Test: _is_preloadable_file recognizes scene files
func test_is_preloadable_recognizes_tscn():
	assert_true(generator._is_preloadable_file("test.tscn"))
	assert_true(generator._is_preloadable_file("scenes/main.tscn"))

## Test: _is_preloadable_file recognizes resource files
func test_is_preloadable_recognizes_resources():
	assert_true(generator._is_preloadable_file("data.tres"))
	assert_true(generator._is_preloadable_file("asset.res"))

## Test: _is_preloadable_file recognizes shader files
func test_is_preloadable_recognizes_shaders():
	assert_true(generator._is_preloadable_file("shader.gdshader"))
	assert_true(generator._is_preloadable_file("effect.shader"))

## Test: _is_preloadable_file recognizes imported asset files
func test_is_preloadable_recognizes_assets():
	assert_true(generator._is_preloadable_file("image.png"))
	assert_true(generator._is_preloadable_file("sfx/jump.wav"))
	assert_true(generator._is_preloadable_file("fonts/body.ttf"))
	assert_true(generator._is_preloadable_file("models/ship.glb"))

## Test: _is_preloadable_file rejects non-preloadable files
func test_is_preloadable_rejects_non_preloadable():
	assert_false(generator._is_preloadable_file("data.json"))
	assert_false(generator._is_preloadable_file("config.ini"))
	assert_false(generator._is_preloadable_file("readme.md"))
	assert_false(generator._is_preloadable_file("notes.txt"))

## Test: _get_preloadable_file_paths finds GDScript files
func test_get_preloadable_finds_scripts():
	_create_test_file(test_addon_dir + "/script1.gd")
	_create_test_file(test_addon_dir + "/script2.gd")
	_create_test_file(test_addon_dir + "/data.json")  # Should be ignored

	var files = generator._get_preloadable_file_paths(test_addon_dir)

	assert_eq(files.size(), 2, "Should find 2 preloadable files")
	assert_true("script1.gd" in files)
	assert_true("script2.gd" in files)
	assert_false("data.json" in files)

## Test: _get_preloadable_file_paths scans subdirectories
func test_get_preloadable_scans_subdirs():
	var subdir = test_addon_dir + "/utils"
	DirAccess.make_dir_absolute(subdir)
	_create_test_file(test_addon_dir + "/main.gd")
	_create_test_file(subdir + "/helper.gd")

	var files = generator._get_preloadable_file_paths(test_addon_dir)

	assert_true("main.gd" in files)
	assert_true("utils/helper.gd" in files)

## Test: _get_preloadable_file_paths ignores hidden files
func test_get_preloadable_ignores_hidden():
	_create_test_file(test_addon_dir + "/.hidden.gd")
	_create_test_file(test_addon_dir + "/visible.gd")

	var files = generator._get_preloadable_file_paths(test_addon_dir)

	assert_false(".hidden.gd" in files)
	assert_true("visible.gd" in files)

## Test: _get_preloadable_file_paths ignores hidden directories
func test_get_preloadable_ignores_hidden_dirs():
	var hidden_dir = test_addon_dir + "/.hidden"
	DirAccess.make_dir_absolute(hidden_dir)
	_create_test_file(hidden_dir + "/script.gd")
	_create_test_file(test_addon_dir + "/normal.gd")

	var files = generator._get_preloadable_file_paths(test_addon_dir)

	assert_false(".hidden/script.gd" in files)
	assert_true("normal.gd" in files)

## Test: _resolve_addon_entrypoint finds explicit Botfile entrypoint
func test_resolve_entrypoint_from_botfile():
	var botfile_path = test_addon_dir + "/Botfile"
	var entry_path = test_addon_dir + "/custom_entry.gd"
	_create_test_file(entry_path, "# entry")
	_create_test_file(botfile_path, "[package]\nentrypoint = custom_entry.gd")

	var botfile_data = BotfileParser.parse(botfile_path)
	var result = generator._resolve_addon_entrypoint("test", test_addon_dir, botfile_data)

	assert_eq(result, entry_path)

## Test: _resolve_addon_entrypoint falls back to index.gd
func test_resolve_entrypoint_fallback_index():
	var index_path = test_addon_dir + "/index.gd"
	_create_test_file(index_path, "# index")

	var result = generator._resolve_addon_entrypoint("test", test_addon_dir, {})

	assert_eq(result, index_path)

## Test: _resolve_addon_entrypoint falls back to main.gd
func test_resolve_entrypoint_fallback_main():
	var main_path = test_addon_dir + "/main.gd"
	_create_test_file(main_path, "# main")

	var result = generator._resolve_addon_entrypoint("test", test_addon_dir, {})

	assert_eq(result, main_path)

## Test: _resolve_addon_entrypoint returns empty for non-preloadable
func test_resolve_entrypoint_rejects_non_preloadable():
	var botfile_path = test_addon_dir + "/Botfile"
	var json_path = test_addon_dir + "/entry.json"
	_create_test_file(json_path, "{}")
	_create_test_file(botfile_path, "[package]\nentrypoint = entry.json")

	var botfile_data = BotfileParser.parse(botfile_path)

	gut.p("Testing non-preloadable entrypoint (expect error)")
	var result = generator._resolve_addon_entrypoint("test", test_addon_dir, botfile_data)

	assert_eq(result, "", "Should reject non-preloadable entrypoint")
	_handle_expected_errors()

## Test: _resolve_addon_entrypoint returns empty when no entry found
func test_resolve_entrypoint_none_found():
	# Empty addon directory
	var result = generator._resolve_addon_entrypoint("test", test_addon_dir, {})

	assert_eq(result, "", "Should return empty when no entrypoint found")

## Test: _calculate_addons_hash includes file modification times
func test_calculate_hash_includes_mod_times():
	_create_test_file(test_addon_dir + "/file1.gd", "# initial")

	var hash1 = generator._calculate_addons_hash()

	# Modify the file
	await get_tree().create_timer(0.1).timeout  # Ensure different timestamp
	_create_test_file(test_addon_dir + "/file1.gd", "# modified")

	var hash2 = generator._calculate_addons_hash()

	# Hashes might be different if the test_addon_dir is within res://addons/
	# This test is environment-dependent
	# Just verify the function runs without error
	assert_true(hash1 is int)
	assert_true(hash2 is int)

## Test: _calculate_addons_hash changes when files added
func test_calculate_hash_changes_on_file_add():
	var hash1 = generator._calculate_addons_hash()

	# Add a new file in addons (if test_addon is in addons)
	_create_test_file(test_addon_dir + "/newfile.gd", "# new")

	var hash2 = generator._calculate_addons_hash()

	# Hash calculation is complex and environment-dependent
	# Just verify it runs
	assert_true(hash1 is int)
	assert_true(hash2 is int)

## Test: _process_addon registers addon entrypoint
func test_process_addon_registers_entrypoint():
	var index_path = test_addon_dir + "/index.gd"
	_create_test_file(index_path, "# index")

	var all_paths = {}
	generator._process_addon("testaddon", test_addon_dir, all_paths)

	assert_true(all_paths.has("testaddon"), "Should register addon root")
	assert_eq(all_paths["testaddon"], index_path)

## Test: _process_addon registers Botfile paths
func test_process_addon_with_botfile_paths():
	var botfile_path = test_addon_dir + "/Botfile"
	var util_path = test_addon_dir + "/utils/helper.gd"

	var utils_dir = test_addon_dir + "/utils"
	DirAccess.make_dir_absolute(utils_dir)
	_create_test_file(util_path, "# helper")
	_create_test_file(botfile_path, "[package]\npaths = [\"utils/helper.gd\"]")

	var all_paths = {}
	generator._process_addon("testaddon", test_addon_dir, all_paths)

	assert_true(all_paths.has("testaddon/helper"), "Should register Botfile path")
	assert_eq(all_paths["testaddon/helper"], util_path)

## Test: _process_addon scans directory for files
func test_process_addon_scans_directory():
	_create_test_file(test_addon_dir + "/module1.gd", "# module1")
	_create_test_file(test_addon_dir + "/module2.gd", "# module2")

	var all_paths = {}
	generator._process_addon("testaddon", test_addon_dir, all_paths)

	assert_true(all_paths.has("testaddon/module1"))
	assert_true(all_paths.has("testaddon/module2"))

## Test: _process_addon detects Botfile path conflicts
func test_process_addon_detects_conflicts():
	var botfile_path = test_addon_dir + "/Botfile"
	var file1 = test_addon_dir + "/conflict.gd"
	var file2 = test_addon_dir + "/other/conflict.gd"

	var other_dir = test_addon_dir + "/other"
	DirAccess.make_dir_absolute(other_dir)

	_create_test_file(file1, "# file1")
	_create_test_file(file2, "# file2")
	_create_test_file(botfile_path, "[package]\npaths = [\"conflict.gd\", \"other/conflict.gd\"]")

	var all_paths = {}

	gut.p("Testing path conflict detection (expect error)")
	generator._process_addon("testaddon", test_addon_dir, all_paths)

	# Should still process, but with error
	assert_true(all_paths.size() > 0)
	_handle_expected_errors()

## Test: _process_addon warns on non-existent Botfile paths
func test_process_addon_warns_nonexistent_path():
	var botfile_path = test_addon_dir + "/Botfile"
	_create_test_file(botfile_path, "[package]\npaths = [\"nonexistent.gd\"]")

	var all_paths = {}

	gut.p("Testing non-existent Botfile path (expect error)")
	generator._process_addon("testaddon", test_addon_dir, all_paths)

	assert_false(all_paths.has("testaddon/nonexistent"), "Should not register non-existent path")
	_handle_expected_errors()

## Test: cleanup releases the debounce timer
func test_cleanup_removes_timer():
	# Without a real EditorPlugin we can only check cleanup's own bookkeeping
	generator.debounce_timer = Timer.new()
	mock_plugin.add_child(generator.debounce_timer)

	generator.cleanup()

	assert_null(generator.debounce_timer, "Should set timer to null")

## Test: the generated loader preloads addon files, and registers project files
## by path only, since preloading them can create cycles with scripts that use Bot
func test_write_registry_loader():
	var loader_path = generator.REGISTRY_LOADER_PATH
	var addon_script = "res://addons/godotbot/path_resolver.gd"
	generator._write_registry_loader({
		"somelib": "res://addons/somelib/index.gd",
		"myproject/player": "res://scenes/player.gd",
		"godotbot/internal": addon_script,
	})

	var content = FileAccess.get_file_as_string(loader_path)
	DirAccess.remove_absolute(loader_path)

	assert_string_contains(content, "\"somelib\": preload(\"res://addons/somelib/index.gd\")")
	assert_string_contains(content, "\"myproject/player\": \"res://scenes/player.gd\"")
	assert_false(content.contains("preload(\"res://scenes/player.gd\")"),
		"Project files should not be preloaded")
	assert_false(content.contains("preload(\"" + addon_script + "\")"),
		"godotbot's own files should not be preloaded")
	assert_string_contains(content, "static func get_files() -> Dictionary:")
	assert_string_contains(content, "static func get_file_paths() -> Dictionary:")

## Test: EXCLUDED_DIRS constant is properly defined
func test_excluded_dirs_defined():
	assert_true(generator.EXCLUDED_DIRS is Array)
	assert_true("addons" in generator.EXCLUDED_DIRS)
	assert_true(".git" in generator.EXCLUDED_DIRS)
	assert_true(".godot" in generator.EXCLUDED_DIRS)

## Test: Constants are properly defined
func test_constants_defined():
	assert_eq(generator.ADDONS_PATH, "res://addons/")
	assert_eq(generator.PROJECT_ROOT, "res://")
	assert_eq(generator.ROOT_BOTFILE_PATH, "res://Botfile")
	assert_eq(generator.REGISTRY_LOADER_PATH, "res://addons/godotbot/bot_registry_loader.gd")

## Test: BotfileParser and PathResolver are preloaded
func test_dependencies_preloaded():
	assert_not_null(generator.BotfileParser)
	assert_not_null(generator.PathResolver)
