extends GutTest
## Unit tests for BotfileParser module
## Tests INI parsing, value parsing, and path mapping

const BotfileParser = preload("res://addons/godotbot/botfile_parser.gd")

var test_botfile_path: String

func before_each():
	test_botfile_path = "res://test_botfile_" + str(Time.get_ticks_msec())

func after_each():
	if FileAccess.file_exists(test_botfile_path):
		DirAccess.remove_absolute(test_botfile_path)

func _create_botfile(content: String):
	var file = FileAccess.open(test_botfile_path, FileAccess.WRITE)
	if file:
		file.store_string(content)
		file.close()

## Test: parse returns empty dict for non-existent file
func test_parse_nonexistent_file():
	var result = BotfileParser.parse("res://this_does_not_exist")

	assert_eq(result, {}, "Should return empty dict for non-existent file")

## Test: parse handles basic section and key-value pairs
func test_parse_basic_structure():
	var content = """
[package]
name = my-project
version = 1.0.0
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_true(result.has("package"), "Should have package section")
	assert_eq(result["package"]["name"], "my-project", "Should parse name correctly")
	assert_eq(result["package"]["version"], "1.0.0", "Should parse version correctly")

## Test: parse ignores comments
func test_parse_ignores_comments():
	var content = """
# This is a comment
[package]
name = test
; This is also a comment
version = 1.0
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_eq(result["package"]["name"], "test", "Should parse despite comments")
	assert_false(result.has("#"), "Should not parse comment lines as sections")

## Test: parse ignores empty lines
func test_parse_ignores_empty_lines():
	var content = """

[package]

name = test

"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_true(result.has("package"), "Should parse despite empty lines")
	assert_eq(result["package"]["name"], "test")

## Test: parse handles quoted string values
func test_parse_quoted_strings():
	var content = """
[package]
name = "quoted value"
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_eq(result["package"]["name"], "quoted value", "Should remove quotes from values")

## Test: parse handles JSON array values
func test_parse_json_arrays():
	var content = """
[package]
paths = ["path1", "path2", "path3"]
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_true(result["package"]["paths"] is Array, "Should parse as array")
	assert_eq(result["package"]["paths"].size(), 3, "Should have 3 elements")
	assert_eq(result["package"]["paths"][0], "path1", "Should parse array values correctly")

## Test: parse handles JSON object values
func test_parse_json_objects():
	var content = """
[settings]
config = {"key": "value", "number": 42}
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_true(result["settings"]["config"] is Dictionary, "Should parse as dictionary")
	assert_eq(result["settings"]["config"]["key"], "value")
	assert_eq(result["settings"]["config"]["number"], 42)

## Test: parse handles multiple sections
func test_parse_multiple_sections():
	var content = """
[package]
name = test

[deps]
some-dep = v1.0

[config]
enabled = true
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_eq(result.keys().size(), 3, "Should have 3 sections")
	assert_true(result.has("package"))
	assert_true(result.has("deps"))
	assert_true(result.has("config"))

## Test: parse handles values without section (global scope)
func test_parse_global_values():
	var content = """
global_key = global_value
[package]
name = test
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_eq(result["global_key"], "global_value", "Should parse global values")
	assert_true(result.has("package"), "Should also parse sections")

## Test: get_value retrieves correct values
func test_get_value_basic():
	var data = {
		"package": {
			"name": "my-project",
			"version": "1.0.0"
		}
	}

	var name = BotfileParser.get_value(data, "package", "name")
	var version = BotfileParser.get_value(data, "package", "version")

	assert_eq(name, "my-project")
	assert_eq(version, "1.0.0")

## Test: get_value returns default for missing values
func test_get_value_with_default():
	var data = {"package": {"name": "test"}}

	var result = BotfileParser.get_value(data, "package", "missing", "default_value")

	assert_eq(result, "default_value", "Should return default for missing key")

## Test: get_value returns null default when not specified
func test_get_value_null_default():
	var data = {"package": {}}

	var result = BotfileParser.get_value(data, "package", "missing")

	assert_null(result, "Should return null when default not specified")

## Test: get_package_name extracts package name
func test_get_package_name():
	var data = {
		"package": {
			"name": "my-awesome-project"
		}
	}

	var name = BotfileParser.get_package_name(data)

	assert_eq(name, "my-awesome-project")

## Test: get_package_name returns empty string when missing
func test_get_package_name_missing():
	var data = {"package": {}}

	var name = BotfileParser.get_package_name(data)

	assert_eq(name, "", "Should return empty string when name missing")

## Test: get_package_name handles non-string values
func test_get_package_name_invalid_type():
	var data = {"package": {"name": 123}}

	var name = BotfileParser.get_package_name(data)

	assert_eq(name, "", "Should return empty string for non-string name")

## Test: get_entrypoint extracts entrypoint path
func test_get_entrypoint():
	var data = {
		"package": {
			"entrypoint": "main.gd"
		}
	}

	var entrypoint = BotfileParser.get_entrypoint(data)

	assert_eq(entrypoint, "main.gd")

## Test: get_entrypoint returns empty string when missing
func test_get_entrypoint_missing():
	var data = {"package": {}}

	var entrypoint = BotfileParser.get_entrypoint(data)

	assert_eq(entrypoint, "")

## Test: get_paths extracts paths array
func test_get_paths():
	var data = {
		"package": {
			"paths": ["path1.gd", "path2.gd"]
		}
	}

	var paths = BotfileParser.get_paths(data)

	assert_true(paths is Array)
	assert_eq(paths.size(), 2)
	assert_eq(paths[0], "path1.gd")

## Test: get_paths returns empty array when missing
func test_get_paths_missing():
	var data = {"package": {}}

	var paths = BotfileParser.get_paths(data)

	assert_eq(paths, [])

## Test: get_paths handles non-array values
func test_get_paths_invalid_type():
	var data = {"package": {"paths": "not-an-array"}}

	var paths = BotfileParser.get_paths(data)

	assert_eq(paths, [], "Should return empty array for non-array paths")

## Test: build_path_mapping creates correct mapping
func test_build_path_mapping_basic():
	var paths = ["utils/helper.gd", "core/main.gd"]
	var base_dir = "res://addons/myaddon"

	var mapping = BotfileParser.build_path_mapping(paths, base_dir)

	assert_true(mapping.has("helper"), "Should map basename 'helper'")
	assert_true(mapping.has("main"), "Should map basename 'main'")
	assert_eq(mapping["helper"], "res://addons/myaddon/utils/helper.gd")
	assert_eq(mapping["main"], "res://addons/myaddon/core/main.gd")

## Test: build_path_mapping handles duplicate basenames
func test_build_path_mapping_duplicates():
	gut.p("Testing duplicate handling (expect warning in output)")
	var paths = ["a/test.gd", "b/test.gd"]
	var base_dir = "res://addons/test"

	var mapping = BotfileParser.build_path_mapping(paths, base_dir)

	# Should warn but keep the last one
	assert_true(mapping.has("test"), "Should still create mapping")

	# Mark the expected warning as handled
	var errors = gut.error_tracker.get_errors_for_test()
	for error in errors:
		error.handled = true

## Test: build_path_mapping ignores empty strings
func test_build_path_mapping_empty_strings():
	var paths = ["valid.gd", "", "  ", "another.gd"]
	var base_dir = "res://test"

	var mapping = BotfileParser.build_path_mapping(paths, base_dir)

	assert_eq(mapping.keys().size(), 2, "Should only map non-empty paths")
	assert_true(mapping.has("valid"))
	assert_true(mapping.has("another"))

## Test: build_path_mapping handles non-string values in array
func test_build_path_mapping_non_strings():
	var paths = ["valid.gd", 123, null, "another.gd"]
	var base_dir = "res://test"

	var mapping = BotfileParser.build_path_mapping(paths, base_dir)

	assert_eq(mapping.keys().size(), 2, "Should skip non-string values")
	assert_true(mapping.has("valid"))
	assert_true(mapping.has("another"))

## Test: parse handles whitespace around keys and values
func test_parse_whitespace_handling():
	var content = """
[package]
  name  =  test-project
version=1.0
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_eq(result["package"]["name"], "test-project", "Should strip whitespace")
	assert_eq(result["package"]["version"], "1.0")

## Test: parse handles section names with special characters
func test_parse_section_names():
	var content = """
[package]
name = test
[deps-v2]
dep = value
"""
	_create_botfile(content)

	var result = BotfileParser.parse(test_botfile_path)

	assert_true(result.has("deps-v2"), "Should handle section names with dashes")
	assert_eq(result["deps-v2"]["dep"], "value")

## Test: build_path_mapping handles directory paths with trailing slash
func test_build_path_mapping_directory():
	# Create a temporary directory structure
	var test_dir = "res://test_temp_dir_" + str(Time.get_ticks_msec())
	DirAccess.make_dir_absolute(test_dir)
	DirAccess.make_dir_absolute(test_dir + "/src")
	DirAccess.make_dir_absolute(test_dir + "/src/subdir")

	# Create test files
	var file1 = FileAccess.open(test_dir + "/src/foo.gd", FileAccess.WRITE)
	file1.store_string("# foo")
	file1.close()

	var file2 = FileAccess.open(test_dir + "/src/subdir/bar.gd", FileAccess.WRITE)
	file2.store_string("# bar")
	file2.close()

	# Test directory path mapping
	var paths = ["src/"]
	var mapping = BotfileParser.build_path_mapping(paths, test_dir)

	# Verify mappings strip the "src/" prefix
	assert_true(mapping.has("foo"), "Should map 'foo' without src/ prefix")
	assert_true(mapping.has("subdir/bar"), "Should map 'subdir/bar' without src/ prefix")
	assert_eq(mapping["foo"], test_dir + "/src/foo.gd")
	assert_eq(mapping["subdir/bar"], test_dir + "/src/subdir/bar.gd")

	# Cleanup
	DirAccess.remove_absolute(test_dir + "/src/foo.gd")
	DirAccess.remove_absolute(test_dir + "/src/subdir/bar.gd")
	DirAccess.remove_absolute(test_dir + "/src/subdir")
	DirAccess.remove_absolute(test_dir + "/src")
	DirAccess.remove_absolute(test_dir)

## Test: build_path_mapping handles multiple directory paths
func test_build_path_mapping_multiple_directories():
	# Create temporary directories
	var test_dir = "res://test_temp_multi_" + str(Time.get_ticks_msec())
	DirAccess.make_dir_absolute(test_dir)
	DirAccess.make_dir_absolute(test_dir + "/src")
	DirAccess.make_dir_absolute(test_dir + "/lib")

	# Create test files
	var file1 = FileAccess.open(test_dir + "/src/main.gd", FileAccess.WRITE)
	file1.store_string("# main")
	file1.close()

	var file2 = FileAccess.open(test_dir + "/lib/util.gd", FileAccess.WRITE)
	file2.store_string("# util")
	file2.close()

	# Test multiple directory paths
	var paths = ["src/", "lib/"]
	var mapping = BotfileParser.build_path_mapping(paths, test_dir)

	assert_true(mapping.has("main"), "Should map 'main' from src/")
	assert_true(mapping.has("util"), "Should map 'util' from lib/")
	assert_eq(mapping["main"], test_dir + "/src/main.gd")
	assert_eq(mapping["util"], test_dir + "/lib/util.gd")

	# Cleanup
	DirAccess.remove_absolute(test_dir + "/src/main.gd")
	DirAccess.remove_absolute(test_dir + "/lib/util.gd")
	DirAccess.remove_absolute(test_dir + "/src")
	DirAccess.remove_absolute(test_dir + "/lib")
	DirAccess.remove_absolute(test_dir)

## Test: build_path_mapping handles mix of files and directories
func test_build_path_mapping_mixed():
	# Create temporary directory
	var test_dir = "res://test_temp_mixed_" + str(Time.get_ticks_msec())
	DirAccess.make_dir_absolute(test_dir)
	DirAccess.make_dir_absolute(test_dir + "/src")

	# Create test files
	var file1 = FileAccess.open(test_dir + "/src/auto.gd", FileAccess.WRITE)
	file1.store_string("# auto")
	file1.close()

	var file2 = FileAccess.open(test_dir + "/manual.gd", FileAccess.WRITE)
	file2.store_string("# manual")
	file2.close()

	# Test mixed paths (directory and file)
	var paths = ["src/", "manual.gd"]
	var mapping = BotfileParser.build_path_mapping(paths, test_dir)

	assert_true(mapping.has("auto"), "Should map 'auto' from src/ directory")
	assert_true(mapping.has("manual"), "Should map 'manual' from explicit file path")
	assert_eq(mapping["auto"], test_dir + "/src/auto.gd")
	assert_eq(mapping["manual"], test_dir + "/manual.gd")

	# Cleanup
	DirAccess.remove_absolute(test_dir + "/src/auto.gd")
	DirAccess.remove_absolute(test_dir + "/manual.gd")
	DirAccess.remove_absolute(test_dir + "/src")
	DirAccess.remove_absolute(test_dir)

## Test: build_path_mapping handles non-existent directory
func test_build_path_mapping_nonexistent_directory():
	gut.p("Testing non-existent directory (expect error in output)")
	var test_dir = "res://test_dir"
	var paths = ["nonexistent/"]

	var mapping = BotfileParser.build_path_mapping(paths, test_dir)

	assert_eq(mapping.keys().size(), 0, "Should return empty mapping for non-existent directory")

	# Mark the expected error as handled
	var errors = gut.error_tracker.get_errors_for_test()
	for error in errors:
		error.handled = true
