1. Create directory in project for the require library, which will include the require editor plugin/registry generator.
2. Create directory godotbot Botfile manager
3. Bundle/preload all of these files into the rust binary
4. Update the bot binary to install the two editor plugins and add the require library to addons as well
5. Update the bot binary to modify the project.godot file if exists, to enable the editor plugins 
    - also provide

```
[application]
config/name="testing"```
