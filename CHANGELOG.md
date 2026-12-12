# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.30] - 2026-12-11

### Added
- Images, audio, fonts and 3D models can be registered in a Botfile and loaded with `Bot.file()`.
- Each installed addon gets a `.bot-package` marker, so `list`, `remove` and dependency lookups find the addon's real directory.

### Changed
- **Breaking:** `Bot.FILES` and `Bot.FILE_PATHS` are removed. Use `Bot.file()`, `Bot.has_file()` and `Bot.get_file_path()` instead.
- Addons install under their own directory name, which can differ from the package name. Upgrading removes files left under the old name, along with their stale plugin entries.
- `install` clears a package's old files before reinstalling it, and removes addons it installed earlier that nothing depends on anymore. Only marked directories are touched, so Asset Library and hand-installed addons are left alone. Nothing is pruned if any package fails to resolve.
- `remove` keeps an addon that another installed package still depends on, and disables the plugin entries of directories it deletes.
- Project files are registered by path rather than preloaded, which avoids preload cycles with scripts that use `Bot`.

### Fixed
- `Bot.file()` now works in exported games, where the editor plugin never runs. The registry is generated into `bot_registry_loader.gd` and loaded on first use.
- Two packages from different authors with the same name now produce a warning instead of one being silently dropped.
- Addons with a root `index.gd` and no Botfile no longer report a false path conflict.
- Updated dependencies to clear RustSec advisories in rustls, rustls-webpki, serde_json, tar, h2 and others.

## [0.0.29] - 2025-12-14

### Added
- alpha release
### Changed

### Fixed

### Removed

## [0.0.28] - 2025-12-14

### Added
- really just need to go through the motions of releasing again since it's been a while since I've touched this project.
### Changed

### Fixed

### Removed
- some dead and unnecessary code

## [0.0.27] - 2025-10-26

### Added

### Changed

### Fixed
windows test issues
### Removed

## [0.0.26] - 2025-10-26

### Added

### Changed

### Fixed

### Removed

## [0.0.25] - 2025-10-26

### Added

### Changed

### Fixed

### Removed

## [0.0.24] - 2025-10-25

### Added

### Changed

### Fixed
ci/cd
### Removed

## [0.0.23] - 2025-10-25

### Added

### Changed

### Fixed
ci/cd workflow whereby a tag added by gha triggers release
### Removed

## [0.0.22] - 2025-10-25

### Added

### Changed

### Fixed
improved code and docs

### Removed

## [0.0.21] - 2025-10-24

### Added
- CI/CD for auto tagging
- GDscript tests + CI/Cd for that as well
### Changed

### Fixed

### Removed

## [0.0.20] - 2025-10-24

### Added

### Changed

### Fixed
Bad assumptions about package structure 
### Removed

## [0.0.19] - 2025-10-23

### Added
godot_version tracking in Botfile as SOT
### Changed

### Fixed

### Removed

## [0.0.18] - 2025-10-22

### Added

### Changed
default plugin placement now sharing space with File Explorer 
### Fixed
Some unhelpful warning logs in godot 
### Removed

## [0.0.17] - 2025-10-22

### Added
Specifying Godot version in Botfile, same defaults, and version specified in project.godot
### Changed

### Fixed

### Removed

## [0.0.16] - 2025-10-22

### Added
Build targets 
### Changed

### Fixed
UTF 8 garbled output in Godot console 
### Removed

## [0.0.15] - 2025-10-22

### Added
godot terminal logging 
### Changed

### Fixed
Fixed TLS issue 
### Removed

## [0.0.14] - 2025-10-22

### Added

### Changed
migrated to ureq lib for http.
### Fixed

### Removed

## [0.0.13] - 2025-10-22

### Added

### Changed

### Fixed

### Removed

## [0.0.12] - 2025-10-22

### Added
Lots of tests.
### Changed
Updated release documentation. significant CICD updates.
### Fixed
Several fixes to the Godot plugin. 
### Removed
Lots of cruft.

## [0.0.11] - 2025-10-22

### Added
### Changed
### Fixed
### Removed

## [0.0.10] - 2025-10-22

### Added
- Initial changelog

[Unreleased]: https://github.com/rdgd/bot/compare/v0.0.30...HEAD
[0.0.30]: https://github.com/rdgd/bot/releases/tag/v0.0.30
[0.0.29]: https://github.com/rdgd/bot/releases/tag/v0.0.29
[0.0.28]: https://github.com/rdgd/bot/releases/tag/v0.0.28
[0.0.27]: https://github.com/rdgd/bot/releases/tag/v0.0.27
[0.0.26]: https://github.com/rdgd/bot/releases/tag/v0.0.26
[0.0.25]: https://github.com/rdgd/bot/releases/tag/v0.0.25
[0.0.24]: https://github.com/rdgd/bot/releases/tag/v0.0.24
[0.0.23]: https://github.com/rdgd/bot/releases/tag/v0.0.23
[0.0.22]: https://github.com/rdgd/bot/releases/tag/v0.0.22
[0.0.21]: https://github.com/rdgd/bot/releases/tag/v0.0.21
[0.0.20]: https://github.com/rdgd/bot/releases/tag/v0.0.20
[0.0.19]: https://github.com/rdgd/bot/releases/tag/v0.0.19
[0.0.18]: https://github.com/rdgd/bot/releases/tag/v0.0.18
[0.0.17]: https://github.com/rdgd/bot/releases/tag/v0.0.17
[0.0.16]: https://github.com/rdgd/bot/releases/tag/v0.0.16
[0.0.15]: https://github.com/rdgd/bot/releases/tag/v0.0.15
[0.0.14]: https://github.com/rdgd/bot/releases/tag/v0.0.14
[0.0.13]: https://github.com/rdgd/bot/releases/tag/v0.0.13
[0.0.12]: https://github.com/rdgd/bot/releases/tag/v0.0.12
[0.0.11]: https://github.com/rdgd/bot/releases/tag/v0.0.11
[0.0.10]: https://github.com/rdgd/bot/releases/tag/v0.0.10
