extends GutTest
## Unit tests for PathResolver module
## Tests extension fallback, directory index detection, and path scanning

const PathResolver = preload("res://addons/godotbot/path_resolver.gd")

var test_dir: String
var dir_access: DirAccess

func before_each():
	# Create temporary test directory structure
	test_dir = "res://test_temp_" + str(Time.get_ticks_msec())
	dir_access = DirAccess.open("res://")
	dir_access.make_dir(test_dir)

func after_each():
	# Cleanup test directory
	_remove_directory_recursive(test_dir)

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

func _create_test_file(path: String, content: String = ""):
	var file = FileAccess.open(path, FileAccess.WRITE)
	if file:
		file.store_string(content)
		file.close()

## Test: resolve_path returns exact file when it exists
func test_resolve_exact_file():
	var file_path = test_dir + "/test.gd"
	_create_test_file(file_path, "# test file")

	var result = PathResolver.resolve_path(test_dir, "test.gd")

	assert_true(result.success, "Should succeed finding exact file")
	assert_eq(result.resolved_path, file_path, "Should return exact file path")
	assert_eq(result.error_message, "", "Should have no error message")

## Test: resolve_path finds file with extension fallback
func test_resolve_with_extension_fallback():
	var file_path = test_dir + "/module.gd"
	_create_test_file(file_path, "# module")

	var result = PathResolver.resolve_path(test_dir, "module")

	assert_true(result.success, "Should succeed with extension fallback")
	assert_eq(result.resolved_path, file_path, "Should resolve to .gd file")

## Test: resolve_path handles multiple extensions (ambiguous)
func test_resolve_ambiguous_extensions():
	_create_test_file(test_dir + "/item.gd", "# gd")
	_create_test_file(test_dir + "/item.tscn", "# scene")

	var result = PathResolver.resolve_path(test_dir, "item")

	assert_false(result.success, "Should fail on ambiguous path")
	assert_gt(result.candidates.size(), 1, "Should have multiple candidates")
	assert_string_contains(result.error_message, "Ambiguous", "Error should mention ambiguity")

## Test: resolve_path finds directory index file
func test_resolve_directory_index():
	var subdir = test_dir + "/mymodule"
	DirAccess.make_dir_absolute(subdir)
	var index_path = subdir + "/index.gd"
	_create_test_file(index_path, "# index")

	var result = PathResolver.resolve_path(test_dir, "mymodule")

	assert_true(result.success, "Should find directory index")
	assert_eq(result.resolved_path, index_path, "Should resolve to index.gd")

## Test: resolve_path prefers index over main
func test_resolve_directory_index_precedence():
	var subdir = test_dir + "/mymodule"
	DirAccess.make_dir_absolute(subdir)
	var index_path = subdir + "/index.gd"
	var main_path = subdir + "/main.gd"
	_create_test_file(index_path, "# index")
	_create_test_file(main_path, "# main")

	var result = PathResolver.resolve_path(test_dir, "mymodule")

	assert_true(result.success, "Should succeed")
	assert_eq(result.resolved_path, index_path, "Should prefer index over main")

## Test: resolve_path falls back to main when no index
func test_resolve_directory_main_fallback():
	var subdir = test_dir + "/mymodule"
	DirAccess.make_dir_absolute(subdir)
	var main_path = subdir + "/main.gd"
	_create_test_file(main_path, "# main")

	var result = PathResolver.resolve_path(test_dir, "mymodule")

	assert_true(result.success, "Should find main as fallback")
	assert_eq(result.resolved_path, main_path, "Should resolve to main.gd")

## Test: resolve_path fails on non-existent path
func test_resolve_nonexistent_path():
	var result = PathResolver.resolve_path(test_dir, "nonexistent")

	assert_false(result.success, "Should fail on non-existent path")
	assert_string_contains(result.error_message, "No file or directory found", "Should explain failure")

## Test: resolve_path fails on directory without index/main
func test_resolve_directory_without_entry():
	var subdir = test_dir + "/empty_module"
	DirAccess.make_dir_absolute(subdir)

	var result = PathResolver.resolve_path(test_dir, "empty_module")

	assert_false(result.success, "Should fail without index or main")
	assert_string_contains(result.error_message, "No index", "Should mention missing index")

## Test: scan_directory builds correct path mapping
func test_scan_directory_basic():
	_create_test_file(test_dir + "/module1.gd", "# module1")
	_create_test_file(test_dir + "/module2.gd", "# module2")

	var path_map = PathResolver.scan_directory(test_dir, "testaddon")

	assert_true(path_map.has("testaddon/module1"), "Should have module1 in map")
	assert_true(path_map.has("testaddon/module2"), "Should have module2 in map")
	assert_eq(path_map["testaddon/module1"], test_dir + "/module1.gd")

## Test: scan_directory handles nested directories
func test_scan_directory_nested():
	var subdir = test_dir + "/utils"
	DirAccess.make_dir_absolute(subdir)
	_create_test_file(subdir + "/helper.gd", "# helper")

	var path_map = PathResolver.scan_directory(test_dir, "testaddon")

	assert_true(path_map.has("testaddon/utils/helper"), "Should have nested module")
	assert_eq(path_map["testaddon/utils/helper"], subdir + "/helper.gd")

## Test: scan_directory registers directory with index
func test_scan_directory_with_index():
	var subdir = test_dir + "/core"
	DirAccess.make_dir_absolute(subdir)
	_create_test_file(subdir + "/index.gd", "# index")

	var path_map = PathResolver.scan_directory(test_dir, "testaddon")

	assert_true(path_map.has("testaddon/core"), "Should register directory with index")
	assert_eq(path_map["testaddon/core"], subdir + "/index.gd")

## Test: scan_directory handles multiple extensions properly
func test_scan_directory_multiple_extensions():
	_create_test_file(test_dir + "/item.gd", "# script")
	_create_test_file(test_dir + "/item.tscn", "# scene")

	var path_map = PathResolver.scan_directory(test_dir, "testaddon")

	assert_true(path_map.has("testaddon/item.gd"), "Should have .gd version")
	assert_true(path_map.has("testaddon/item.tscn"), "Should have .tscn version")
	assert_false(path_map.has("testaddon/item"), "Should not have ambiguous base path")

## Test: scan_directory ignores hidden files
func test_scan_directory_ignores_hidden():
	_create_test_file(test_dir + "/.hidden.gd", "# hidden")
	_create_test_file(test_dir + "/visible.gd", "# visible")

	var path_map = PathResolver.scan_directory(test_dir, "testaddon")

	assert_false(path_map.has("testaddon/.hidden"), "Should ignore hidden files")
	assert_true(path_map.has("testaddon/visible"), "Should include visible files")

## Test: scan_directory only includes preloadable files
func test_scan_directory_preloadable_only():
	_create_test_file(test_dir + "/script.gd", "# script")
	_create_test_file(test_dir + "/data.json", "# json")
	_create_test_file(test_dir + "/scene.tscn", "# scene")

	var path_map = PathResolver.scan_directory(test_dir, "testaddon")

	assert_true(path_map.has("testaddon/script"), "Should include .gd files")
	assert_true(path_map.has("testaddon/scene"), "Should include .tscn files")
	assert_false(path_map.has("testaddon/data"), "Should exclude .json files")
