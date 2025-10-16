# Overview
This project is a CLI for managing Godot dependencies. Given a github author, project, and release tag, it will download and unzip the contents into your project's `addons/` folder.

This tool does not hook into any central registry.

## Motivation
1. I worked on a game and I would like to reuse components of it and didn't see a super clear path forward for that other than copy-pasta.
2. I like feeling like a wizard by way of interacting with a terminal. Sue me! I also like being able to commit a declaration of dependencies (and maybe even a lockfile eventually) to my project in a way that is clear, data-oriented, and lives in the root of my project in a simple manifest... sue me twice!
3. This is a hobbyist project which I'm using as a vehicle for learning more about the Rust programming language.


# Installation
Two options:
1. Download your choice of release from this Github project and put it somewhere on your `$PATH`
2. Clone the repo and build it yourself. `cargo build` and put it somewhere on your `$PATH` 

# How to use
Bot uses a bot.toml file to define dependencies. Right now `[deps]` is the only section. In this section, dependencies are defined by a key (string of "github-username/github-project-name") with a value of a release tag.

1. Create a `bot.toml` file manually or use the command `bot new`
2. Add your dependencies to the `bot.toml` file manually or use the command `bot add ${author/project} ${version}`
3. Run command `bot install`

# Example
```toml
[deps]
ghuser/project = "v0.1.0"
ghuser/project = "name-of-tag"
```

# Roadmap
There isn't one right now, but off the cuff I'd like to, in no particular order:
* Cleanup archives after they are unpacked
* Implement private repo dependencies
* Implement lockfiles
* Develop out the `add` command
* Improve error messaging to the user
* Write an official and pretty manual

Contributions are welcome, however I make no guarantees around my attentiveness and further development.
