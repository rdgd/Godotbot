@tool
extends VBoxContainer
## Bot dock UI controller
## Handles Botfile editing with auto-save (2s debounce) and file watching (1s poll)
## Windows: Attempts native bot.exe first, falls back to WSL if needed

var plugin_instance
var botfile_path: String
var botfile_data = {}
var auto_save_timer: Timer  # 2s debounce timer
var file_watcher_timer: Timer  # 1s polling for external changes
var last_botfile_modified_time: int = 0
var botfile_existed: bool = false

@onready var no_botfile_panel = $MainScroll/StatusContainer/NoBotfilePanel
@onready var botfile_panel = $MainScroll/StatusContainer/BotfilePanel
@onready var botfile_container = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer
@onready var actions_container = $MainScroll/StatusContainer/ActionsPanel/ActionsContainer
@onready var name_edit = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/PackageSection/NameContainer/NameEdit
@onready var version_edit = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/PackageSection/VersionContainer/VersionEdit
@onready var entrypoint_edit = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/PackageSection/EntrypointContainer/EntrypointEdit
@onready var paths_list = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/PackageSection/PathsSection/PathsScroll/PathsList
@onready var path_edit = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/PackageSection/PathsSection/AddPathContainer/PathEdit
@onready var add_path_btn = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/PackageSection/PathsSection/AddPathContainer/AddPathBtn
@onready var deps_list = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/DepsSection/DepsScroll/DepsList
@onready var init_botfile_btn = $MainScroll/StatusContainer/NoBotfilePanel/NoBotfileContainer/InitButtonContainer/InitBotfileBtn
@onready var save_btn = $MainScroll/StatusContainer/ActionsPanel/ActionsContainer/QuickActionsGrid/SaveBtn
@onready var install_btn = $MainScroll/StatusContainer/ActionsPanel/ActionsContainer/QuickActionsGrid/InstallBtn
@onready var refresh_btn = $MainScroll/StatusContainer/ActionsPanel/ActionsContainer/QuickActionsGrid/RefreshBtn
@onready var clean_btn = $MainScroll/StatusContainer/ActionsPanel/ActionsContainer/QuickActionsGrid/CleanBtn
@onready var add_dep_btn = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/DepsSection/AddDepContainer/AddDepBtn
@onready var save_indicator = $MainScroll/StatusContainer/StatusRow/SaveIndicator
@onready var token_edit = $MainScroll/StatusContainer/ConfigPanel/ConfigContainer/GitHubTokenContainer/TokenRow/TokenEdit
@onready var set_token_btn = $MainScroll/StatusContainer/ConfigPanel/ConfigContainer/GitHubTokenContainer/TokenRow/SetTokenBtn
@onready var clear_token_btn = $MainScroll/StatusContainer/ConfigPanel/ConfigContainer/GitHubTokenContainer/TokenRow/ClearTokenBtn
@onready var token_status_label = $MainScroll/StatusContainer/ConfigPanel/ConfigContainer/GitHubTokenContainer/TokenStatusLabel
@onready var status_label = $MainScroll/StatusContainer/StatusRow/StatusLabel

func _ready():
	init_botfile_btn.pressed.connect(_on_init_pressed)
	install_btn.pressed.connect(_on_install_pressed)
	clean_btn.pressed.connect(_on_clean_pressed)
	save_btn.pressed.connect(_on_save_pressed)
	add_dep_btn.pressed.connect(_on_add_dep_pressed)
	add_path_btn.pressed.connect(_on_add_path_pressed)
	refresh_btn.pressed.connect(_on_refresh_pressed)
	set_token_btn.pressed.connect(_on_set_token_pressed)
	clear_token_btn.pressed.connect(_on_clear_token_pressed)

	name_edit.text_changed.connect(_on_botfile_changed)
	version_edit.text_changed.connect(_on_botfile_changed)
	entrypoint_edit.text_changed.connect(_on_botfile_changed)

	auto_save_timer = Timer.new()
	auto_save_timer.wait_time = 2.0
	auto_save_timer.one_shot = true
	auto_save_timer.timeout.connect(_auto_save)
	add_child(auto_save_timer)

	file_watcher_timer = Timer.new()
	file_watcher_timer.wait_time = 1.0
	file_watcher_timer.timeout.connect(_check_file_changes)
	add_child(file_watcher_timer)
	file_watcher_timer.start()

	call_deferred("check_bot_installation")
	call_deferred("check_botfile")
	call_deferred("check_github_token")

## Called by godotbot.gd during plugin initialization
## @param plugin: EditorPlugin instance providing access to editor interface
func initialize(plugin):
	plugin_instance = plugin
	botfile_path = plugin.botfile_path

func check_bot_installation():
	var test_result = execute_bot_command("help")
	if test_result["exit_code"] != 0 or test_result["output"].size() == 0:
		push_error("Godotbot: Bot binary not found. Exit code: " + str(test_result["exit_code"]))

func check_botfile():
	var project_path = ProjectSettings.globalize_path("res://")
	botfile_path = project_path + "Botfile"

	if FileAccess.file_exists(botfile_path):
		load_botfile()
		no_botfile_panel.visible = false
		botfile_panel.visible = true
		install_btn.disabled = false
		save_btn.disabled = false
		refresh_btn.disabled = false
		clean_btn.disabled = false
		botfile_existed = true
	else:
		no_botfile_panel.visible = true
		botfile_panel.visible = false
		install_btn.disabled = true
		save_btn.disabled = true
		refresh_btn.disabled = true
		clean_btn.disabled = true
		botfile_existed = false

func load_botfile():
	var file = FileAccess.open(botfile_path, FileAccess.READ)
	if file:
		var content = file.get_as_text()
		file.close()
		parse_botfile(content)
		update_ui()
		last_botfile_modified_time = FileAccess.get_modified_time(botfile_path)
	else:
		push_error("Godotbot: Failed to open Botfile at: " + botfile_path)

## Parse TOML-like Botfile format
## Handles [package] and [deps] sections with JSON array/object support
## @param content: Raw Botfile text content to parse
func parse_botfile(content: String):
	botfile_data = {"package": {}, "deps": {}}
	var current_section = ""

	for line in content.split("\n"):
		line = line.strip_edges()

		if line.begins_with("[") and line.ends_with("]"):
			current_section = line.substr(1, line.length() - 2)
		elif line.contains("=") and current_section != "":
			var parts = line.split("=", true, 1)
			if parts.size() == 2:
				var key = parts[0].strip_edges()
				var value_str = parts[1].strip_edges()
				var value

				# Handle JSON arrays or objects (new bracket notation for local deps)
				if value_str.begins_with("[") or value_str.begins_with("{"):
					var json = JSON.new()
					var error = json.parse(value_str)
					if error == OK:
						value = json.get_data()
					else:
						value = value_str.trim_prefix('"').trim_suffix('"')
				else:
					value = value_str.trim_prefix('"').trim_suffix('"')

				if current_section == "package":
					botfile_data["package"][key] = value
				elif current_section == "deps":
					botfile_data["deps"][key] = value

func update_ui():
	if botfile_data.has("package"):
		name_edit.text = botfile_data["package"].get("name", "")
		version_edit.text = botfile_data["package"].get("version", "")
		entrypoint_edit.text = botfile_data["package"].get("entrypoint", "")

		for child in paths_list.get_children():
			child.queue_free()

		var paths = botfile_data["package"].get("paths", [])
		if paths is Array:
			for path in paths:
				add_path_ui(path)

	for child in deps_list.get_children():
		child.queue_free()

	if botfile_data.has("deps"):
		for dep_name in botfile_data["deps"]:
			add_dep_ui(dep_name, botfile_data["deps"][dep_name])

func add_dep_ui(dep_name: String, dep_value):
	var hbox = HBoxContainer.new()

	# Determine if this is a local or GitHub dependency
	var is_local = false
	var display_text = ""

	if dep_value is Dictionary and dep_value.has("path"):
		is_local = true
		display_text = "Local: " + str(dep_value["path"])
	else:
		display_text = str(dep_value)

	# Package type indicator
	var type_label = Label.new()
	type_label.text = "[Local]" if is_local else "[GitHub]"
	type_label.custom_minimum_size.x = 70
	type_label.modulate = Color(0.6, 0.8, 1.0) if is_local else Color(0.8, 1.0, 0.6)
	hbox.add_child(type_label)

	var name_label = Label.new()
	name_label.text = dep_name
	name_label.custom_minimum_size.x = 150
	hbox.add_child(name_label)

	var value_label = Label.new()
	value_label.text = display_text
	value_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hbox.add_child(value_label)

	var edit_btn = Button.new()
	edit_btn.text = "Edit"
	edit_btn.pressed.connect(_on_edit_dep.bind(dep_name, dep_value, hbox))
	hbox.add_child(edit_btn)

	var remove_btn = Button.new()
	remove_btn.text = "×"
	remove_btn.pressed.connect(_on_remove_dep.bind(dep_name, hbox))
	hbox.add_child(remove_btn)

	deps_list.add_child(hbox)

func _on_edit_dep(dep_name: String, dep_value, container: HBoxContainer):
	_show_dependency_dialog(dep_name, dep_value, container)

func _on_remove_dep(dep_name: String, container: HBoxContainer):
	if botfile_data.has("deps") and botfile_data["deps"].has(dep_name):
		botfile_data["deps"].erase(dep_name)
	container.queue_free()
	_on_botfile_changed()

## Show dialog for adding or editing a dependency
## @param existing_name: Name of existing dep (empty for new)
## @param existing_value: Value of existing dep (null for new)
## @param existing_container: UI container to update (null for new)
func _show_dependency_dialog(existing_name: String = "", existing_value = null, existing_container: HBoxContainer = null):
	var dialog = AcceptDialog.new()
	dialog.title = "Edit Dependency" if existing_name != "" else "Add Dependency"
	dialog.min_size = Vector2(500, 250)

	var vbox = VBoxContainer.new()
	vbox.custom_minimum_size = Vector2(450, 200)

	# Package type selection
	var type_hbox = HBoxContainer.new()
	var type_label = Label.new()
	type_label.text = "Package Type:"
	type_label.custom_minimum_size.x = 120
	type_hbox.add_child(type_label)

	var type_option = OptionButton.new()
	type_option.add_item("GitHub", 0)
	type_option.add_item("Local", 1)
	type_option.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	type_hbox.add_child(type_option)
	vbox.add_child(type_hbox)

	# GitHub-specific fields container
	var github_container = VBoxContainer.new()

	# Repository field (this becomes the key for GitHub packages)
	var repo_hbox = HBoxContainer.new()
	var repo_label = Label.new()
	repo_label.text = "Repository:"
	repo_label.custom_minimum_size.x = 120
	repo_hbox.add_child(repo_label)

	var repo_input = LineEdit.new()
	repo_input.placeholder_text = "author/repository"
	repo_input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	repo_hbox.add_child(repo_input)
	github_container.add_child(repo_hbox)

	# Version field
	var version_hbox = HBoxContainer.new()
	var version_label = Label.new()
	version_label.text = "Version:"
	version_label.custom_minimum_size.x = 120
	version_hbox.add_child(version_label)

	var version_input = LineEdit.new()
	version_input.placeholder_text = "v1.0.0"
	version_input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	version_hbox.add_child(version_input)
	github_container.add_child(version_hbox)

	vbox.add_child(github_container)

	# Local-specific fields container
	var local_container = VBoxContainer.new()
	local_container.visible = false

	# Name field (only for local packages - this becomes the key)
	var name_hbox = HBoxContainer.new()
	var name_label = Label.new()
	name_label.text = "Name:"
	name_label.custom_minimum_size.x = 120
	name_hbox.add_child(name_label)

	var name_input = LineEdit.new()
	name_input.placeholder_text = "my-addon"
	name_input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_hbox.add_child(name_input)
	local_container.add_child(name_hbox)

	# Path field
	var path_hbox = HBoxContainer.new()
	var path_label = Label.new()
	path_label.text = "Path:"
	path_label.custom_minimum_size.x = 120
	path_hbox.add_child(path_label)

	var path_input = LineEdit.new()
	path_input.placeholder_text = "../path/to/addon"
	path_input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	path_hbox.add_child(path_input)

	var browse_btn = Button.new()
	browse_btn.text = "Browse..."
	path_hbox.add_child(browse_btn)

	local_container.add_child(path_hbox)
	vbox.add_child(local_container)

	# Set initial values for editing
	if existing_value != null:
		if existing_value is Dictionary and existing_value.has("path"):
			# Local package
			type_option.selected = 1
			name_input.text = existing_name
			path_input.text = str(existing_value["path"])
			github_container.visible = false
			local_container.visible = true
			if existing_name != "":
				name_input.editable = false  # Don't allow renaming existing deps
		else:
			# GitHub package
			type_option.selected = 0
			repo_input.text = existing_name  # The key IS the repository
			version_input.text = str(existing_value)
			if existing_name != "":
				repo_input.editable = false  # Don't allow changing repository

	# Handle type change
	var update_visibility = func():
		var is_local = type_option.selected == 1
		github_container.visible = not is_local
		local_container.visible = is_local

	type_option.item_selected.connect(func(_idx): update_visibility.call())

	# Browse button for local path
	browse_btn.pressed.connect(func():
		var file_dialog = FileDialog.new()
		file_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
		file_dialog.access = FileDialog.ACCESS_FILESYSTEM
		file_dialog.dir_selected.connect(func(dir: String):
			var project_path = ProjectSettings.globalize_path("res://")
			var relative_path = dir.replace(project_path, "").trim_prefix("/")
			if not relative_path.begins_with(".."):
				relative_path = "./" + relative_path
			path_input.text = relative_path
		)
		dialog.add_child(file_dialog)
		file_dialog.popup_centered(Vector2(800, 600))
	)

	dialog.add_child(vbox)
	plugin_instance.get_editor_interface().get_base_control().add_child(dialog)

	dialog.confirmed.connect(func():
		if not botfile_data.has("deps"):
			botfile_data["deps"] = {}

		if type_option.selected == 1:  # Local
			var name_val = name_input.text.strip_edges()
			var path_val = path_input.text.strip_edges()

			if name_val == "":
				push_warning("Godotbot: Name cannot be empty")
				return
			if path_val == "":
				push_warning("Godotbot: Path cannot be empty")
				return

			botfile_data["deps"][name_val] = {"path": path_val}
		else:  # GitHub
			var repo_val = repo_input.text.strip_edges()
			var version_val = version_input.text.strip_edges()

			if repo_val == "":
				push_warning("Godotbot: Repository cannot be empty")
				return
			if version_val == "":
				push_warning("Godotbot: Version cannot be empty")
				return

			# For GitHub, use bot add command if it's a new dependency
			if existing_name == "":
				_run_bot_add(repo_val, version_val)
				return
			else:
				# For editing existing GitHub deps, update the version
				botfile_data["deps"][repo_val] = version_val

		# Update UI from modified botfile_data
		if existing_container != null:
			existing_container.queue_free()
		update_ui()  # Update from in-memory data, don't reload from disk
		_on_botfile_changed()  # Trigger auto-save
	)

	dialog.popup_centered()

func add_path_ui(path_value: String):
	var hbox = HBoxContainer.new()

	var path_label = Label.new()
	path_label.text = path_value
	path_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hbox.add_child(path_label)

	var remove_btn = Button.new()
	remove_btn.text = "×"
	remove_btn.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	remove_btn.pressed.connect(_on_remove_path.bind(path_value, hbox))
	hbox.add_child(remove_btn)

	paths_list.add_child(hbox)

func _on_remove_path(path_value: String, container: HBoxContainer):
	if botfile_data.has("package") and botfile_data["package"].has("paths"):
		var paths = botfile_data["package"]["paths"]
		if paths is Array:
			var idx = paths.find(path_value)
			if idx >= 0:
				paths.remove_at(idx)
	container.queue_free()
	_on_botfile_changed()

func _on_add_path_pressed():
	var path_input = path_edit.text.strip_edges()
	if path_input != "":
		if not botfile_data.has("package"):
			botfile_data["package"] = {}
		if not botfile_data["package"].has("paths"):
			botfile_data["package"]["paths"] = []

		var paths = botfile_data["package"]["paths"]
		if paths is Array and not paths.has(path_input):
			paths.append(path_input)
			add_path_ui(path_input)
			path_edit.text = ""
			_on_botfile_changed()

func _on_add_dep_pressed():
	# Open the dependency dialog for adding a new dependency
	_show_dependency_dialog()

func _run_bot_add(repo: String, version: String):
	var result = execute_bot_command("add " + repo + " " + version)
	if result["exit_code"] == 0:
		check_botfile()
	else:
		push_error("Godotbot: Failed to add dependency (exit code: " + str(result["exit_code"]) + ")")

func _on_init_pressed():
	var result = execute_bot_command("init")
	if result["exit_code"] == 0:
		check_botfile()
	else:
		push_error("Godotbot: Failed to initialize Botfile (exit code: " + str(result["exit_code"]) + ")")

func _on_save_pressed():
	_perform_save()

func _perform_save():
	if not botfile_data.has("package"):
		botfile_data["package"] = {}

	botfile_data["package"]["name"] = name_edit.text.strip_edges()
	botfile_data["package"]["version"] = version_edit.text.strip_edges()

	var entrypoint_value = entrypoint_edit.text.strip_edges()
	if entrypoint_value != "":
		botfile_data["package"]["entrypoint"] = entrypoint_value
	elif botfile_data["package"].has("entrypoint"):
		botfile_data["package"].erase("entrypoint")

	# Dependencies are now managed directly in botfile_data via the dialog
	# No need to rebuild from UI since deps are no longer editable inline

	var content = generate_botfile_content()
	var file = FileAccess.open(botfile_path, FileAccess.WRITE)

	if file:
		file.store_string(content)
		file.close()
		last_botfile_modified_time = FileAccess.get_modified_time(botfile_path)

		save_indicator.text = "✓ Saved"
		save_indicator.modulate = Color(0.4, 1, 0.4, 1)

		await get_tree().create_timer(2.0).timeout
		save_indicator.text = ""
	else:
		push_error("Godotbot: Failed to write Botfile to: " + botfile_path)
		save_indicator.text = "✗ Error"
		save_indicator.modulate = Color(1, 0.4, 0.4, 1)

## Debounced auto-save - restarts 2s timer on every edit
## @param _new_text: Optional text parameter from signal (unused)
func _on_botfile_changed(_new_text: String = ""):
	save_indicator.text = "• Unsaved"
	save_indicator.modulate = Color(1, 1, 0.4, 1)
	if auto_save_timer:
		auto_save_timer.start()

func _auto_save():
	_perform_save()

## Poll Botfile modification time every 1s - reloads if externally changed
func _check_file_changes():
	var file_exists = FileAccess.file_exists(botfile_path)

	if botfile_existed and not file_exists:
		push_warning("Godotbot: Botfile was deleted")
		no_botfile_panel.visible = true
		botfile_panel.visible = false
		install_btn.disabled = true
		save_btn.disabled = true
		refresh_btn.disabled = true
		clean_btn.disabled = true
		save_indicator.text = ""
		botfile_existed = false
		last_botfile_modified_time = 0
		return

	if not botfile_existed and file_exists:
		check_botfile()
		return

	if file_exists:
		var current_modified_time = FileAccess.get_modified_time(botfile_path)
		if current_modified_time != last_botfile_modified_time and current_modified_time > 0:
			last_botfile_modified_time = current_modified_time
			load_botfile()
			save_indicator.text = "↻ Reloaded"
			save_indicator.modulate = Color(0.4, 0.7, 1, 1)
			await get_tree().create_timer(2.0).timeout
			save_indicator.text = ""

func generate_botfile_content() -> String:
	var content = "[package]\n"

	if botfile_data.has("package"):
		for key in botfile_data["package"]:
			var value = botfile_data["package"][key]
			if value is Array:
				if value.size() > 0:
					content += key + ' = ' + JSON.stringify(value) + '\n'
			else:
				content += key + ' = "' + str(value) + '"\n'

	content += "\n[deps]\n"

	if botfile_data.has("deps"):
		for key in botfile_data["deps"]:
			var value = botfile_data["deps"][key]
			# Use bracket notation for local dependencies
			if value is Dictionary:
				content += key + ' = ' + JSON.stringify(value) + '\n'
			else:
				content += key + ' = "' + str(value) + '"\n'

	return content

func check_github_token():
	var result = execute_bot_command("config get github-token")

	if result["exit_code"] == 0 and result["output"].size() > 0:
		var token_value = result["output"][0].strip_edges()
		if token_value != "" and token_value != "None" and not token_value.begins_with("Error"):
			token_status_label.text = "✓ Token configured"
			token_status_label.modulate = Color(0.4, 1, 0.4, 1)
		else:
			token_status_label.text = "⚠ No token set"
			token_status_label.modulate = Color(1, 1, 0.4, 1)
	else:
		token_status_label.text = "? Token status unknown"
		token_status_label.modulate = Color(0.7, 0.7, 0.7, 1)
		push_warning("Godotbot: Could not check GitHub token status")

func _on_set_token_pressed():
	var token = token_edit.text.strip_edges()

	if token == "":
		push_warning("Godotbot: No token provided")
		token_status_label.text = "✗ No token provided"
		token_status_label.modulate = Color(1, 0.4, 0.4, 1)
		return

	set_token_btn.disabled = true
	await get_tree().process_frame

	var result = execute_bot_command("config set github-token " + token)

	if result["exit_code"] == 0:
		token_status_label.text = "✓ Token configured"
		token_status_label.modulate = Color(0.4, 1, 0.4, 1)
		token_edit.text = ""
	else:
		token_status_label.text = "✗ Failed to set token"
		token_status_label.modulate = Color(1, 0.4, 0.4, 1)
		push_error("Godotbot: Failed to set GitHub token. Exit code: " + str(result["exit_code"]))

	set_token_btn.disabled = false

func _on_clear_token_pressed():
	clear_token_btn.disabled = true
	await get_tree().process_frame

	var result = execute_bot_command("config set github-token \"\"")

	if result["exit_code"] == 0:
		token_status_label.text = "⚠ No token set"
		token_status_label.modulate = Color(1, 1, 0.4, 1)
		token_edit.text = ""
	else:
		push_error("Godotbot: Failed to clear GitHub token. Exit code: " + str(result["exit_code"]))

	clear_token_btn.disabled = false

## Update status label with message and color
## @param message: Text to display (empty string to clear)
## @param color: Color to use (default white)
func update_status(message: String, color: Color = Color.WHITE):
	status_label.text = message
	status_label.modulate = color

## Print bot command output to Godot console
## @param command: The command that was run
## @param result: Dictionary with "exit_code" and "output" from execute_bot_command
func print_command_output(command: String, result: Dictionary):
	if result["output"].size() > 0:
		print("Godotbot: Running 'bot " + command + "'")
		for line in result["output"]:
			if line.strip_edges() != "":
				print("  " + line)

	if result["exit_code"] == 0:
		print("Godotbot: Command completed successfully")
	else:
		print("Godotbot: Command failed with exit code " + str(result["exit_code"]))

func _on_install_pressed():
	install_btn.disabled = true
	update_status("Installing dependencies...", Color(0.4, 0.7, 1))
	await get_tree().process_frame

	var result = execute_bot_command("install")
	print_command_output("install", result)

	if result["exit_code"] == 0:
		update_status("✓ Install complete", Color(0.4, 1, 0.4))
		if plugin_instance and plugin_instance.get_editor_interface():
			plugin_instance.get_editor_interface().get_resource_filesystem().scan()
	else:
		update_status("✗ Install failed", Color(1, 0.4, 0.4))
		push_error("Godotbot: Failed to install dependencies (exit code: " + str(result["exit_code"]) + ")")

	await get_tree().create_timer(3.0).timeout
	update_status("", Color.WHITE)
	install_btn.disabled = false

func _on_clean_pressed():
	clean_btn.disabled = true
	update_status("Cleaning cache...", Color(0.4, 0.7, 1))
	await get_tree().process_frame

	var result = execute_bot_command("clean")
	print_command_output("clean", result)

	if result["exit_code"] == 0:
		update_status("✓ Cache cleaned", Color(0.4, 1, 0.4))
	else:
		update_status("✗ Clean failed", Color(1, 0.4, 0.4))
		push_error("Godotbot: Failed to clean cache (exit code: " + str(result["exit_code"]) + ")")

	await get_tree().create_timer(3.0).timeout
	update_status("", Color.WHITE)
	clean_btn.disabled = false

func _on_refresh_pressed():
	check_botfile()

## Locate bot executable - Windows checks multiple paths before falling back to PATH
## @return Full path to bot executable or "bot.exe"/"bot" as fallback
func find_bot_executable() -> String:
	var os_name = OS.get_name()

	if os_name == "Windows":
		var possible_paths = [
			OS.get_environment("USERPROFILE") + "\\.local\\bin\\bot.exe",
			OS.get_environment("LOCALAPPDATA") + "\\Programs\\bot\\bot.exe",
			"C:\\Program Files\\bot\\bot.exe",
			"bot.exe"
		]

		for path in possible_paths:
			if path != "bot.exe" and FileAccess.file_exists(path):
				return path

		var where_output = []
		var where_exit = OS.execute("cmd.exe", ["/c", "where", "bot.exe"], where_output, true)
		if where_exit == 0 and where_output.size() > 0:
			var found_path = where_output[0].strip_edges()
			if found_path != "":
				return found_path

		return "bot.exe"
	else:
		return "bot"

## Execute bot CLI command in project directory
## Returns: {"exit_code": int, "output": Array[String]}
## Windows: Tries native bot.exe first, falls back to WSL if command fails
## @param command: Bot CLI command string (e.g., "install", "add repo v1.0")
## @return Dictionary with "exit_code" (int) and "output" (Array[String])
func execute_bot_command(command: String) -> Dictionary:
	var project_path = ProjectSettings.globalize_path("res://")
	var output = []
	var exit_code = -1
	var os_name = OS.get_name()

	if os_name == "Windows":
		var bot_path = find_bot_executable()
		# Use --ascii flag for Windows to avoid Unicode encoding issues
		var full_command = "cd /d \"" + project_path + "\" && \"" + bot_path + "\" --ascii " + command
		exit_code = OS.execute("cmd.exe", ["/c", full_command], output, true)

		if exit_code != 0:
			if output.size() > 0:
				push_error("Godotbot: " + "\n".join(output))

		if exit_code != 0 and output.size() == 0:
			var wsl_path = convert_windows_to_wsl_path(project_path)
			output.clear()
			exit_code = OS.execute("wsl", ["bash", "-c", "cd '" + wsl_path + "' && bot " + command], output, true)
	elif os_name == "macOS" or os_name == "Linux" or os_name == "FreeBSD" or os_name == "NetBSD" or os_name == "OpenBSD" or os_name == "BSD":
		var shell_command = "cd '" + project_path + "' && bot " + command
		exit_code = OS.execute("sh", ["-c", shell_command], output, true)
		if exit_code != 0 and output.size() > 0:
			push_error("Godotbot: " + "\n".join(output))
	else:
		exit_code = OS.execute("bot", command.split(" "), output, true)

	return {"exit_code": exit_code, "output": output}

## Convert Windows path to WSL format: C:\foo\bar -> /mnt/c/foo/bar
## @param windows_path: Windows-style path with backslashes and drive letter
## @return WSL-style path with /mnt/ prefix
func convert_windows_to_wsl_path(windows_path: String) -> String:
	var path = windows_path.replace("\\", "/")
	if path.length() >= 2 and path[1] == ":":
		var drive = path[0].to_lower()
		path = "/mnt/" + drive + path.substr(2)
	return path

