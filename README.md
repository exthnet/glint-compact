# Glint Compact

[日本語](README.ja.md) · [Download](https://github.com/exthnet/glint-compact/releases/latest) · [Upstream Glint](https://github.com/Cyronius/glint)

A small Windows hardware monitor with a **single-row, always-on-top window** and **high-contrast tray graphs**. Choose which measurements to display from the right-click menu.

![Rendered compact readout examples](docs/compact.png)

This is an independent, MIT-licensed fork of [Cyronius/glint v0.4.1](https://github.com/Cyronius/glint/tree/v0.4.1). The sampler and native Windows integration derive from the original; the compact renderer, selection plumbing, tray contrast and distribution workflow are changed here. It is not an official upstream release.

## Install

Download a ZIP from [Releases](https://github.com/exthnet/glint-compact/releases/latest), extract it, then run `GlintCompact.exe`:

- **arm64**: Snapdragon and other Windows on ARM PCs.
- **x64**: Intel/AMD Windows PCs.

The ZIP contains the executable, documentation and license. Releases include SHA-256 checksums. The binaries are unsigned. No administrator rights are needed for the app's preferences or startup entry.

## Choose your measurements

Right-click the window or tray icon to check/uncheck any item. Selection and display size are saved; the window grows or shrinks to fit.

| Item | Window label | Reading |
| --- | --- | --- |
| CPU | `C` | Processor time in use |
| Memory | `M` | Physical RAM in use |
| GPU | `G` | Primary GPU's busiest engine type |
| Network | `NW` | Busiest physical adapter as a share of its link speed |
| NPU | `N` | NPU's busiest engine type, when exposed by the driver |
| Disk activity | `D` | Disk active time |
| Firmware temperature | `T` | Hottest firmware thermal zone, in °C |
| Disk space | `S C:76% D:24%` | Used capacity per fixed drive |

The default is `C M G NW` (CPU, memory, GPU and network). NPU is optional and starts hidden; enable it from the menu to add `N`. The same selection controls the tray strips, in the saved order (initially the table's order). Disk capacity has no single percentage, so it appears in the window and hover text rather than as a strip. An unavailable optional measurement is shown as `--` in the window and tooltip. All items can be hidden; the tray remains accessible.

For an NPU-focused display, uncheck Network and check NPU: `C M G N`. `NW` always means Network; `N` always means NPU.

## Customise the order

Right-click the window or tray, then choose **Order → item → Move left / up in tray** or **Move right / down in tray**. Moves swap neighbouring visible items. The window runs left-to-right; the tray and tooltip use the same order from top to bottom. Moves beyond either end are disabled.

The order is saved and restored after restarting, including the positions of hidden items. **Order → Reset order** restores the default sequence without changing which items are enabled. Disk capacity remains window/tooltip-only.

## Controls

| Action | Result |
| --- | --- |
| Drag anywhere on the window | Move it; the position is saved |
| Left-click tray icon | Show/hide the window |
| Right-click window/tray | Select items, size, startup, hide, reset position, or exit |
| Small / Normal / Large | 85% / 100% / 125%, in addition to Windows display scaling |
| Start with Windows | Toggle this user's login startup entry |
| Always on top | Toggle topmost placement; saved across restarts, enabled by default. Turning it off also stops periodic topmost maintenance |

Normal launches have no title bar or taskbar button. The window stays on top by default. The four-item default is 244 × 26 at 96 DPI; selecting more items changes its width. Readings update every second while the window is visible and every two seconds while hidden.

### Tray graphs

![Rendered tray examples at zero, typical and high load](docs/tray.png)

The narrow colour marks at the left identify the rows even at zero load. Only the bar **to the right** of each mark represents utilisation. The background is opaque, with dark separators and bright colours. Above: synthetic examples enlarged for clarity, plus native 16-pixel versions.

## Hardware and interpretation

Windows x64 or ARM64 and working performance counters are required. Hardware telemetry has been checked on a Snapdragon X2 Elite PC running Windows 11. The code is built/tested separately for both architectures; hardware sensor behaviour on other PCs is not implied by those tests.

- CPU uses `% Processor Time`; Task Manager may use a different utilisation metric.
- GPU/NPU discovery uses WDDM; the NPU needs a compatible driver exposing compute-adapter counters. A low or zero reading is not proof that an AI application used the NPU.
- Network is a percentage of link speed, not MB/s. It is not the sum of all adapters.
- Temperature is a firmware thermal zone, **not CPU core temperature**. The meaning depends on the PC manufacturer. Current telemetry percentages and temperature are clamped to 0–100 by the inherited sampler.
- Disk capacity is sampled approximately every 30 visible ticks (about 60 seconds when the window is hidden).

## Preferences and coexistence

Settings are stored at `%APPDATA%\GlintCompact\config.json`. Startup uses the `Glint Compact` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. The original app's configuration, startup value and single-instance mutex are separate.

The startup entry remembers the full executable path. If you move the app, turn “Start with Windows” off and on again. To remove it, disable startup, exit, and remove the extracted folder. The preferences folder can be removed separately if desired.

## Build and test

Install Rust stable and Visual Studio C++ build tools with the Windows SDK and the desired MSVC architecture. From a developer PowerShell:

```powershell
rustup component add rustfmt clippy
rustup target add aarch64-pc-windows-msvc # or x86_64-pc-windows-msvc
./scripts/build.ps1 -Architecture arm64 -Check
```

The script formats/checks nothing in place: it validates formatting, runs Clippy/tests, then creates a release ZIP under `dist/`. On the CI workflow, native x64 and ARM64 Windows runners each run the checks and build their own package. Pushing a `compact-v*` tag publishes a release only after both builds succeed. See [CONTRIBUTING.md](CONTRIBUTING.md) and [CHANGELOG.md](CHANGELOG.md).

## License and credits

MIT; see [LICENSE](LICENSE). Original Glint copyright © 2026 Cyrus Attoun. Compact changes copyright © 2026 Glint Compact contributors. The original README is preserved as [UPSTREAM-README.md](UPSTREAM-README.md); inherited specs document the upstream design.
