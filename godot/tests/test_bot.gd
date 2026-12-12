extends GutTest
## Unit tests for Bot module
## Tests file loading, registry access, and error handling

const BotScript = preload("res://addons/godotbot/bot.gd")
const LOADER_PATH = "res://addons/godotbot/bot_registry_loader.gd"

# Real scripts from the plugin, used as stand-ins for registered files
const LIB_PATH = "res://addons/godotbot/path_resolver.gd"
const LIB_CORE_PATH = "res://addons/godotbot/botfile_parser.gd"
const PROJECT_FILE_PATH = "res://addons/godotbot/bot_validator.gd"

var lib = load(LIB_PATH)
var lib_core = load(LIB_CORE_PATH)

func before_each():
	BotScript._set_registry(
		{
			"mylib": lib,
			"mylib/core": lib_core,
		},
		{
			"mylib": LIB_PATH,
			"mylib/core": LIB_CORE_PATH,
			"myproject/utils": PROJECT_FILE_PATH,
		}
	)

func after_each():
	BotScript._set_registry({}, {})
	if FileAccess.file_exists(LOADER_PATH):
		DirAccess.remove_absolute(LOADER_PATH)

func _handle_expected_errors():
	for error in gut.error_tracker.get_errors_for_test():
		error.handled = true

## Test: file() returns the preloaded resource for addon files
func test_file_returns_preloaded_resource():
	assert_eq(BotScript.file("mylib"), lib)
	assert_eq(BotScript.file("mylib/core"), lib_core)

## Test: file() loads project files, which are registered by path only
func test_file_loads_project_files_by_path():
	var result = BotScript.file("myproject/utils")

	assert_not_null(result)
	assert_eq(result.resource_path, PROJECT_FILE_PATH)

## Test: file() with dynamic=true loads from the path even when preloaded
func test_file_dynamic_loads_from_path():
	var result = BotScript.file("mylib", true)

	assert_not_null(result)
	assert_eq(result.resource_path, LIB_PATH)

## Test: file() accepts an extension the registry key doesn't have
func test_file_falls_back_to_path_without_extension():
	assert_eq(BotScript.file("mylib/core.gd"), lib_core)

## Test: file() returns null for paths that aren't registered
func test_file_nonexistent_returns_null():
	gut.p("Testing Bot.file() with non-existent path (expect error in output)")
	var result = BotScript.file("this/path/does/not/exist")

	assert_null(result)
	_handle_expected_errors()

## Test: file() returns null for an addon that has sub-paths but no root entry
func test_file_addon_without_root_entry():
	BotScript._set_registry({}, {"norootlib/a": LIB_PATH, "norootlib/b": LIB_CORE_PATH})

	gut.p("Testing addon without root entry (expect error in output)")
	var result = BotScript.file("norootlib")

	assert_null(result)
	_handle_expected_errors()

## Test: file() returns null for ambiguous paths that differ only by extension
func test_file_ambiguous_extension_returns_null():
	BotScript._set_registry({}, {
		"amb/thing.gd": LIB_PATH,
		"amb/thing.tscn": LIB_CORE_PATH,
	})

	gut.p("Testing ambiguous extension detection (expect error in output)")
	var result = BotScript.file("amb/thing")

	assert_null(result)
	_handle_expected_errors()

## Test: file() loads the generated registry when nothing populated it, which is
## the situation in an exported game where the editor plugin never runs
func test_file_lazy_loads_generated_registry():
	var loader = FileAccess.open(LOADER_PATH, FileAccess.WRITE)
	loader.store_string(
		"extends RefCounted\n\n"
		+ "static func get_files() -> Dictionary:\n"
		+ "\treturn {\"generated\": preload(\"" + LIB_PATH + "\")}\n\n"
		+ "static func get_file_paths() -> Dictionary:\n"
		+ "\treturn {\"generated\": \"" + LIB_PATH + "\"}\n"
	)
	loader.close()
	BotScript._set_registry({}, {})

	var result = BotScript.file("generated")

	assert_not_null(result, "Should populate the registry from " + LOADER_PATH)
	assert_eq(result.resource_path, LIB_PATH)
	assert_true(BotScript.has_file("generated"))

## Test: has_file reflects the registry
func test_has_file():
	assert_true(BotScript.has_file("mylib"))
	assert_true(BotScript.has_file("myproject/utils"))
	assert_false(BotScript.has_file("nonexistent/module"))

## Test: get_file_path returns the registered path or an empty string
func test_get_file_path():
	assert_eq(BotScript.get_file_path("mylib/core"), LIB_CORE_PATH)
	assert_eq(BotScript.get_file_path("nonexistent/module"), "")

## Test: list_files returns every registered key, including project files
func test_list_files():
	var files = BotScript.list_files()
	files.sort()

	assert_eq(files, ["mylib", "mylib/core", "myproject/utils"])

## Test: list_addon_files returns the addon's root and its sub-paths only
func test_list_addon_files():
	BotScript._set_registry({}, {
		"mylib": LIB_PATH,
		"mylib/core": LIB_CORE_PATH,
		"mylibrary": LIB_PATH,
	})

	var files = BotScript.list_addon_files("mylib")
	files.sort()

	assert_eq(files, ["mylib", "mylib/core"])

## Test: list_addon_files returns an empty array for unknown addons
func test_list_addon_files_nonexistent():
	assert_eq(BotScript.list_addon_files("nonexistent_addon_xyz_123"), [])
