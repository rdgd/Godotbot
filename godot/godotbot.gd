@tool
extends EditorPlugin
## Godotbot plugin entry point
## Combines Bot file loading system and editor UI dock panel
## - Bot.file() API for loading addon files with compile-time preloading
## - Registry auto-generation from res://addons/
## - Editor dock panel for managing Botfiles and dependencies
## - Ctrl+B toggles dock visibility

const RegistryGenerator = preload("res://addons/godotbot/registry_generator.gd")

var dock_instance
var registry_generator: RegistryGenerator
var botfile_path: String
var shortcut: Shortcut
var dock_visible: bool = true

func _enter_tree() -> void:
	# Initialize registry generator for Bot.file() system
	registry_generator = RegistryGenerator.new()
	registry_generator.initialize(self)

	# Initialize editor UI dock
	var scene = preload("res://addons/godotbot/bot_dock.tscn")
	if scene == null:
		push_error("Godotbot: Failed to load bot_dock.tscn")
		return

	dock_instance = scene.instantiate()
	if dock_instance == null:
		push_error("Godotbot: Failed to instantiate dock")
		return

	add_control_to_dock(DOCK_SLOT_LEFT_BL, dock_instance)
	botfile_path = ProjectSettings.globalize_path("res://Botfile")

	if dock_instance.has_method("initialize"):
		dock_instance.initialize(self)

	shortcut = Shortcut.new()
	var input_event = InputEventKey.new()
	input_event.keycode = KEY_B
	input_event.ctrl_pressed = true
	shortcut.events = [input_event]

	print("Godotbot: Ready! (Bot.file() API + Editor UI)")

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

func _exit_tree() -> void:
	if registry_generator:
		registry_generator.cleanup()
		registry_generator = null

	if dock_instance:
		remove_control_from_docks(dock_instance)
		dock_instance.queue_free()
