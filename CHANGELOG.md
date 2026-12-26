# Changelog

All notable changes to Soplos Panel are documented in this file.

## [3.0.0-4] - 2026-12-27

### Added

- Soplos Sway Settings (`soplos-sway-settings`) in the Customize category of
  the catalog, with its screenshots and description in all eight languages. It
  can only be installed on the Sway desktop.

## [3.0.0-3] - 2026-12-19

### Added

- Soplos Sway Ricing (`soplos-sway-ricing`) in the Customize category of the
  catalog, with its screenshots and description in all eight languages.
- The panel recognizes the Sway desktop, and Soplos Sway Ricing can only be
  installed on it.

## [3.0.0-2] - 2026-12-15

### Added

- Soplos Terminal (`soplos-terminal`) in the System category of the catalog,
  with its screenshots and description in all eight languages.

## [3.0.0-1] - 2026-12-11

### Changed

- The sheet of ISO Builder shows the screenshots and the description of its
  3.0 version.
- `tools/catalog.py` rebuilds the catalog from the metainfo and screenshots of
  each project.

## [3.0.0] - 2026-12-10

First stable release.

### Added

- Catalog of the 20 applications of Soplos Linux, by category (system,
  customization, boot, development and live ISO) and with a search box.
- A sheet for each application with its screenshots and full description.
- Install, open, update and uninstall. Install is disabled where the
  application does not fit the desktop or the boot loader, outside a live
  session for those of the ISO, or when no repository has the package.
- Removing an application never takes anything else with it.
- Eight languages.
