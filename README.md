# Overview
This project is a CLI for managing Godot dependencies. Given a github project release, it will download and unzip the contents into your project's `res://addons/` folder.

# Installation
Download your choice of release from this Github project and put it somewhere on your `$PATH`

# How to use
Bot uses a bot.toml file to define dependencies. Right now `[deps]` is the only section. In this section, dependencies are defined by a key (string of "github-username/github-project-name") with a value of a release tag.

1. Create a `bot.toml` file manually or use the command `bot new`
2. Add your dependencies to the `bot.toml` file manually or use the command `bot add ${author/project} ${version}`
3. Run command `bot install`

# Example
```toml
[deps]
"ghuser/project" = "0.1.0"

