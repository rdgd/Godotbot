@tool
extends EditorPlugin

const RegistryGenerator = preload("res://addons/godotbot/registry_generator.gd")
const Bot = preload("res://addons/godotbot/bot.gd")
const scene = preload("res://addons/godotbot/bot_dock.tscn")

var botfile_path: String = ProjectSettings.globalize_path("res://Botfile")
var dock_instance
var registry_generator: RegistryGenerator
var shortcut: Shortcut = Shortcut.new()
var input_event = InputEventKey.new()
var dock_visible: bool = true

func _enter_tree() -> void:
	# Initialize registry generator for Bot.file() system
	registry_generator = RegistryGenerator.new()
	registry_generator.initialize(self)

	# Load and populate Bot registry
	_initialize_bot_registry()

	# Initialize editor UI dock
	if scene == null:
		push_error("Godotbot: Failed to load bot_dock.tscn")
		return

	dock_instance = scene.instantiate()
	if dock_instance == null:
		push_error("Godotbot: Failed to instantiate dock")
		return

	add_control_to_dock(DOCK_SLOT_LEFT_BL, dock_instance)

	if dock_instance.has_method("initialize"):
		dock_instance.initialize(self)

	input_event.keycode = KEY_B
	input_event.ctrl_pressed = true
	shortcut.events = [input_event]

	print("Godotbot: Initialized.")

func _input(event: InputEvent) -> void:
	if event is InputEventKey and shortcut and shortcut.matches_event(event) and event.is_pressed() and not event.is_echo():
		toggle_dock_visibility()
		get_viewport().set_input_as_handled()

## Toggle dock visibility - triggered by Ctrl+B shortcut
func toggle_dock_visibility():
	if dock_instance:
		dock_visible = !dock_visible
		if dock_visible:
			add_control_to_dock(DOCK_SLOT_LEFT_BL, dock_instance)
		else:
			remove_control_from_docks(dock_instance)

func _initialize_bot_registry() -> void:
	var loader_path = "res://addons/godotbot/bot_registry_loader.gd"
	var loader = load(loader_path)
	if not loader:
		push_warning("Godotbot: Registry loader not found, will be generated on first file change")
		return

	var files = loader.get_files()
	var paths = loader.get_file_paths()
	Bot._set_registry(files, paths)
	print("Godotbot: Loaded %d files into registry" % files.size())

## Called by registry_generator when registry is updated
func _reload_bot_registry() -> void:
	# Wait a moment for file system to update
	await get_tree().create_timer(0.1).timeout
	_initialize_bot_registry()

func _exit_tree() -> void:
	if registry_generator:
		registry_generator.cleanup()
		registry_generator = null

	if dock_instance:
		remove_control_from_docks(dock_instance)
		dock_instance.queue_free()
