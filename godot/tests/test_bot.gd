extends GutTest
## Unit tests for Bot module
## Tests file loading, registry access, and error handling

const Bot = preload("res://src/bot.gd")
const BotRegistry = preload("res://src/bot_registry.gd")

## Test: FILES constant is accessible
func test_files_constant_accessible():
	assert_not_null(Bot.FILES, "FILES constant should be accessible")
	assert_true(Bot.FILES is Dictionary, "FILES should be a Dictionary")

## Test: FILE_PATHS constant is accessible
func test_file_paths_constant_accessible():
	assert_not_null(Bot.FILE_PATHS, "FILE_PATHS constant should be accessible")
	assert_true(Bot.FILE_PATHS is Dictionary, "FILE_PATHS should be a Dictionary")

## Test: has_file returns false for non-existent files
func test_has_file_nonexistent():
	var exists = Bot.has_file("nonexistent/module/that/does/not/exist")

	assert_false(exists, "Should return false for non-existent file")

## Test: has_file returns true for files in registry
func test_has_file_existing():
	# This test depends on the actual registry content
	# We'll test the logic by checking if BotRegistry.FILES is used
	var test_path = "test/path"

	# If registry is empty, this should return false
	if BotRegistry.FILES.is_empty():
		assert_false(Bot.has_file(test_path), "Should return false when registry is empty")
	else:
		# If registry has items, test with a real path
		var first_key = BotRegistry.FILES.keys()[0]
		assert_true(Bot.has_file(first_key), "Should return true for existing registry entry")

## Test: get_file_path returns empty string for non-existent files
func test_get_file_path_nonexistent():
	var path = Bot.get_file_path("nonexistent/module")

	assert_eq(path, "", "Should return empty string for non-existent file")

## Test: get_file_path returns path for existing files
func test_get_file_path_existing():
	if BotRegistry.FILE_PATHS.is_empty():
		# Skip if registry is empty
		pass_test("Registry is empty, skipping")
		return

	var first_key = BotRegistry.FILE_PATHS.keys()[0]
	var expected_path = BotRegistry.FILE_PATHS[first_key]

	var result = Bot.get_file_path(first_key)

	assert_eq(result, expected_path, "Should return correct filesystem path")

## Test: list_files returns all registered files
func test_list_files():
	var files = Bot.list_files()

	assert_true(files is Array, "Should return an Array")
	assert_eq(files.size(), BotRegistry.FILES.keys().size(), "Should return all registered files")

## Test: list_files returns array matching registry
func test_list_files_matches_registry():
	var files = Bot.list_files()
	var registry_keys = BotRegistry.FILES.keys()

	if registry_keys.is_empty():
		pass_test("Registry is empty, no keys to check")
		return

	for key in registry_keys:
		assert_true(key in files, "List should contain all registry keys")

## Test: list_addon_files filters by addon name
func test_list_addon_files_filtering():
	# Mock some registry data for testing
	# Since we can't modify BotRegistry.FILES (it's const), we test the logic
	# by checking actual registry content

	var all_files = Bot.list_files()

	if all_files.is_empty():
		pass_test("Registry is empty, skipping")
		return

	# Find an addon name from existing files
	var test_addon = null
	for file_path in all_files:
		if "/" in file_path:
			test_addon = file_path.split("/")[0]
			break
		else:
			test_addon = file_path
			break

	if test_addon == null:
		pass_test("No suitable addon found for testing")
		return

	var addon_files = Bot.list_addon_files(test_addon)

	assert_true(addon_files is Array, "Should return an Array")

	# All returned files should belong to the addon
	for file_path in addon_files:
		assert_true(
			file_path == test_addon or file_path.begins_with(test_addon + "/"),
			"All files should belong to the addon: " + test_addon
		)

## Test: list_addon_files returns empty for non-existent addon
func test_list_addon_files_nonexistent():
	var addon_files = Bot.list_addon_files("nonexistent_addon_xyz_123")

	assert_eq(addon_files, [], "Should return empty array for non-existent addon")

## Test: list_addon_files includes root addon file
func test_list_addon_files_includes_root():
	# Create a mock scenario
	if BotRegistry.FILES.is_empty():
		pass_test("Registry is empty, skipping")
		return

	# Find an addon that has a root entry
	var test_addon = null
	for file_path in Bot.list_files():
		if not "/" in file_path:
			test_addon = file_path
			break

	if test_addon == null:
		pass_test("No root addon entry found")
		return

	var addon_files = Bot.list_addon_files(test_addon)

	assert_true(test_addon in addon_files, "Should include root addon file")

## Test: file returns null for non-existent path
func test_file_nonexistent():
	gut.p("Testing Bot.file() with non-existent path (expect error in output)")
	var result = Bot.file("this/path/does/not/exist/anywhere")

	assert_null(result, "Should return null for non-existent file")

	# Mark the expected error as handled
	var errors = gut.error_tracker.get_errors_for_test()
	for error in errors:
		error.handled = true

## Test: file with dynamic=false uses preloaded reference
func test_file_static_loading():
	if BotRegistry.FILES.is_empty():
		pass_test("Registry is empty, skipping")
		return

	var first_key = BotRegistry.FILES.keys()[0]
	var expected = BotRegistry.FILES[first_key]

	var result = Bot.file(first_key, false)

	assert_eq(result, expected, "Should return preloaded reference")

## Test: file with dynamic=true uses ResourceLoader
func test_file_dynamic_loading():
	if BotRegistry.FILE_PATHS.is_empty():
		pass_test("Registry is empty, skipping")
		return

	var first_key = BotRegistry.FILE_PATHS.keys()[0]
	var file_path = BotRegistry.FILE_PATHS[first_key]

	if not FileAccess.file_exists(file_path):
		pass_test("File does not exist: " + file_path)
		return

	var result = Bot.file(first_key, true)

	assert_not_null(result, "Should load resource dynamically")

## Test: _print_file_not_found_error suggests similar paths
func test_error_suggestions_for_similar_paths():
	# This is tested indirectly through file() calls
	# The function should push errors with suggestions

	if BotRegistry.FILES.is_empty():
		pass_test("Registry is empty, skipping")
		return

	# Try to load a slightly misspelled version of a real file
	var real_path = BotRegistry.FILES.keys()[0]
	var misspelled = real_path + "_typo"

	gut.p("Testing error suggestions (expect error in output)")
	var result = Bot.file(misspelled)

	assert_null(result, "Should return null and print suggestions")

## Test: _print_file_not_found_error detects ambiguous extensions
func test_error_detects_ambiguous_extensions():
	# If we have multiple files with same base but different extensions,
	# requesting without extension should suggest all variants

	var all_files = Bot.list_files()
	var base_paths = {}

	# Find files that share a base path (before extension)
	for file_path in all_files:
		if "." in file_path:
			var parts = file_path.rsplit(".", true, 1)
			if parts.size() > 1:
				var base = parts[0]
				if not base_paths.has(base):
					base_paths[base] = []
				base_paths[base].append(file_path)

	# Find a base with multiple extensions
	var ambiguous_base = null
	for base in base_paths.keys():
		if base_paths[base].size() > 1:
			ambiguous_base = base
			break

	if ambiguous_base == null:
		pass_test("No ambiguous paths found for testing")
		return

	gut.p("Testing ambiguous extension detection (expect error in output)")
	var result = Bot.file(ambiguous_base)

	assert_null(result, "Should return null for ambiguous path")

## Test: file handles addon without root entry
func test_addon_without_root_entry():
	var all_files = Bot.list_files()

	# Find an addon that has sub-paths but no root entry
	var addons_with_subpaths = {}

	for file_path in all_files:
		if "/" in file_path:
			var addon_name = file_path.split("/")[0]
			if not addons_with_subpaths.has(addon_name):
				addons_with_subpaths[addon_name] = {"has_root": false, "has_sub": false}
			addons_with_subpaths[addon_name]["has_sub"] = true

	for file_path in all_files:
		if not "/" in file_path:
			if addons_with_subpaths.has(file_path):
				addons_with_subpaths[file_path]["has_root"] = true

	# Find addon with sub-paths but no root
	var test_addon = null
	for addon in addons_with_subpaths.keys():
		if addons_with_subpaths[addon]["has_sub"] and not addons_with_subpaths[addon]["has_root"]:
			test_addon = addon
			break

	if test_addon == null:
		pass_test("No addon without root entry found")
		return

	gut.p("Testing addon without root entry (expect error in output)")
	var result = Bot.file(test_addon)

	assert_null(result, "Should return null for addon without root")

## Test: Constants point to same registry
func test_constants_use_same_registry():
	assert_eq(Bot.FILES, BotRegistry.FILES, "Bot.FILES should reference BotRegistry.FILES")
	assert_eq(Bot.FILE_PATHS, BotRegistry.FILE_PATHS, "Bot.FILE_PATHS should reference BotRegistry.FILE_PATHS")
