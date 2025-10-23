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
@onready var dep_name_edit = $MainScroll/StatusContainer/BotfilePanel/BotfileContainer/DepsSection/AddDepContainer/DepNameEdit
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
## Handles [package] and [deps] sections with JSON array support for paths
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

				if value_str.begins_with("["):
					var json = JSON.new()
					var error = json.parse(value_str)
					value = json.get_data() if error == OK else []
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

func add_dep_ui(dep_name: String, dep_value: String):
	var hbox = HBoxContainer.new()

	var name_label = Label.new()
	name_label.text = dep_name + ":"
	name_label.custom_minimum_size.x = 100
	hbox.add_child(name_label)

	var value_edit = LineEdit.new()
	value_edit.text = dep_value
	value_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	value_edit.set_meta("dep_name", dep_name)
	value_edit.text_changed.connect(_on_botfile_changed)
	hbox.add_child(value_edit)

	var remove_btn = Button.new()
	remove_btn.text = "×"
	remove_btn.pressed.connect(_on_remove_dep.bind(dep_name, hbox))
	hbox.add_child(remove_btn)

	deps_list.add_child(hbox)

func _on_remove_dep(dep_name: String, container: HBoxContainer):
	if botfile_data.has("deps") and botfile_data["deps"].has(dep_name):
		botfile_data["deps"].erase(dep_name)
	container.queue_free()
	_on_botfile_changed()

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
	var dep_input = dep_name_edit.text.strip_edges()
	if dep_input != "":
		var parts = dep_input.split(" ")
		if parts.size() >= 2:
			_run_bot_add(parts[0], parts[1])
		else:
			if not botfile_data.has("deps"):
				botfile_data["deps"] = {}
			botfile_data["deps"][dep_input] = ""
			add_dep_ui(dep_input, "")
		dep_name_edit.text = ""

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

	if not botfile_data.has("deps"):
		botfile_data["deps"] = {}

	botfile_data["deps"].clear()
	for child in deps_list.get_children():
		if child is HBoxContainer:
			var name_label = child.get_child(0)
			var value_edit = child.get_child(1)
			if name_label and value_edit and value_edit is LineEdit:
				var dep_name = name_label.text.trim_suffix(":")
				var dep_value = value_edit.text.strip_edges()
				botfile_data["deps"][dep_name] = dep_value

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
			content += key + ' = "' + value + '"\n'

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

