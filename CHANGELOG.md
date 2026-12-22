# Changelog

## Unreleased

- Add a persistent Always on top toggle to the window/tray context menu, enabled by default. Disabling it also stops periodic topmost maintenance.
- Reassert topmost placement every visible update and after resume/Explorer restart, without changing focus, position or size. Pause maintenance during menus and dragging, and respect OS-hidden/minimised windows.

## 0.1.0

First public compact fork, based on Cyronius/glint v0.4.1.

- Single-row, always-on-top window without a title bar or taskbar button.
- Default to CPU, memory, GPU and Network (`C M G NW`); label the optional NPU as `N`.
- Select CPU, memory, GPU, NPU, disk activity, network, firmware temperature and disk space from the right-click menu.
- Reorder visible items from the Order menu; save the sequence across restarts and synchronise window, tray and tooltip. Reset order independently of item visibility.
- Selected items control both the window and tray; disk space is per drive and appears in the window and tooltip only.
- Window width follows the selection, including multiple disk volumes.
- High-contrast opaque tray graphs with fixed colour keys, visible at zero load.
- Unavailable optional measurements display `--` in the window and tooltip.
- Refresh tooltip values even when graph pixels do not change.
- Separate preferences and startup entry from the upstream app; three display sizes.
- Windows x64 and ARM64 packages, tests and automated releases.
