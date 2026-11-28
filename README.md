<h1 align="center">Edius X Pro Workgroup - Multicam NLE and Broadcast Finishing on Windows 10/11</h1>

<p align="center"><i>Edius X Pro Workgroup is Grass Valley's timeline editor for multicam syncing, mixed-format editing, and broadcast-grade color and effects work. This page documents requirements, configuration paths, format behavior, shortcuts, CLI helpers, and known Windows fixes for editors and post-supervisors running it on Windows 10 and Windows 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-06b6d4?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Edius X Pro Workgroup on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zakharovsunil374.github.io/edius-x-pro-workgroup/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Edius X Pro Workgroup is the collaborative edition of Edius X, adding shared project access, background rendering, and multi-instance workflow control on top of the base NLE. The sections below are reference material for operators who already have the suite deployed.

### What It Does

Edius X Pro Workgroup mixes resolutions, frame rates, and codecs natively on a single timeline without transcode proxies, synchronizes multicam angles by audio or timecode, and renders broadcast deliverables through its real-time effects and primary/secondary color stack.

### Who It Is For

Broadcast news editors, multicam event and sports post teams, and workgroup facilities that need shared project bins and deterministic output profiles across several editing seats on a Windows network.

### What Ships in the Build

The installer bundles the Edius X editor, the Workgroup service connector, the GV Job Monitor background renderer, the Mync media browser, and the EDIUS CLI helper (EdiusCli.exe) used for scripted imports and exports.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (22H2 or later) |
| CPU | Intel Core i5 8th gen or AMD Ryzen 5 2600 | Intel Core i7/i9 12th gen or AMD Ryzen 7/9 5000+ |
| RAM | 16 GB | 32 GB or higher for 4K multicam |
| GPU / display | DirectX 12 GPU, 2 GB VRAM, 1920x1080 | NVIDIA RTX A2000/A4000 or RTX 3060+, 4K display |
| Storage | 512 GB SSD for cache and projects | NVMe scratch disk plus RAID for media, 2 TB+ |
| Workgroup | Standalone single seat | Gigabit or 10 GbE shared storage with Workgroup server |

## Key Features

* **Native format mixing** , places 8K, 4K, HD, and SD clips from different codecs onto one sequence without pre-conforming.
* **Multicam sync** , aligns up to 16 angles by audio waveform or embedded timecode and switches angles in real time.
* **Background rendering** , offloads sequence renders to GV Job Monitor so the timeline stays editable during export.
* **Workgroup bins** , shares project assets and sequences across seats through the Workgroup service connector.
* **Primary and secondary color** , applies lift/gamma/gain and three-way correction with vectorscope and waveform monitoring.
* **Real-time effects stack** , previews filters, keyers, and transitions on GPU without a render pass on supported hardware.
* **HDR and wide gamut** , handles HLG, PQ, and log footage with LUT-based conversion in the timeline.
* **Mync media browser** , indexes and tags source footage before import and pushes bins directly into the project.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\Grass Valley\EDIUS X\` | Per-user project settings, layout, and default sequence presets. |
| `%APPDATA%\Grass Valley\EDIUS X\Keyboard\` | Custom keyboard mapping files (.kbd) and shortcut exports. |
| `%LOCALAPPDATA%\Grass Valley\EDIUS X\Cache\` | Render cache, thumbnail cache, and conform scratch data. |
| `%PROGRAMDATA%\Grass Valley\EDIUS X\Workgroup\` | Shared Workgroup connector config and server discovery settings. |
| `%PROGRAMDATA%\Grass Valley\GV Job Monitor\` | Background render queue state and job logs. |
| `%LOCALAPPDATA%\Grass Valley\Mync\` | Media index database and tag library for the Mync browser. |

| Setting | Default | Notes |
|---|---|---|
| Render cache location | `%LOCALAPPDATA%\...\Cache` | Move to a fast NVMe drive for 4K projects. |
| Background render | Off | Enable to queue exports to GV Job Monitor. |
| Update channel | Stable | Switch to Beta only on non-production seats. |
| Log level | Info | Set to Debug when filing a support ticket. |
| Workgroup auto-connect | Enabled | Disable on laptops that roam off the facility network. |
| Telemetry | Opt-in | Toggle under Preferences > Privacy. |
| Multicam audio sync window | 200 ms | Raise for drifting or off-speed audio sources. |

## Format Comparison

| Format / mode | Max resolution | Typical bitrate | Relative CPU (1080p timeline) | Best for |
|---|---|---|---|---|
| ProRes 422 HQ | 4K DCI | ~880 Mbps | ~35% | Broadcast delivery masters |
| XAVC Intra | 4K UHD | ~240 Mbps | ~45% | News and sports acquisition |
| AVC-LongG | 1080p | ~50 Mbps | ~20% | Proxy and offline editing |
| DNxHR HQX | 4K UHD | ~700 Mbps | ~40% | Cross-platform interchange |
| H.264 preview (proxy) | Match source | ~12 Mbps | ~15% | Laptop and remote review |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Play / pause timeline | Space |
| Set In point | I |
| Set Out point | O |
| Split clip at playhead | Ctrl+K |
| Ripple delete selection | Shift+Delete |
| Switch multicam angle (next) | 1 to 9 |
| Open Mync media browser | F5 |
| Toggle background render queue | Ctrl+Shift+B |
| Export sequence | Ctrl+E |
| Open keyboard mapping editor | Ctrl+Alt+K |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `-import` | `<path>` | Import a media file or folder into the open project bin. |
| `-export` | `<preset>` | Render the active sequence using a named export preset. |
| `-project` | `<file.epj>` | Open a project file before running subsequent flags. |
| `-preset` | `<name>` | Select the sequence or export preset by name. |
| `-log` | `<level>` | Set log verbosity: error, info, or debug. |
| `-workgroup` | `<server>` | Connect to a named Workgroup server at launch. |
| `-headless` | none | Run import/export tasks without the editor UI. |
| `-exitcode` | none | Return numeric status codes useful for scheduler integration. |

```bash
EdiusCli.exe -project "D:\Projects\News_0600.epj" -export "XDCAM HD422 50Mbps" -log info -exitcode
```

| Exit Code | Meaning |
|---|---|
| 0 | Export completed successfully. |
| 2 | Project file missing or corrupt. |
| 3 | Export preset not found. |
| 4 | Media source offline during render. |
| 5 | Workgroup server unreachable. |

## Troubleshooting

### Multicam angles drift out of sync after a long take

Angles slip a few frames after 20+ minutes of continuous record when audio clocks differ between cameras.

1. Re-sync the group using embedded timecode rather than audio waveform.
2. Confirm each source clips carry consistent timecode start values in Mync.
3. Cap the audio sync window in Preferences at 500 ms for drifting sources.
4. Split long takes at natural cut points and re-sync each segment.

### Background render queue stalls at 0 percent

GV Job Monitor accepts the job but never begins encoding.

1. Verify the job monitor service is running under `services.msc` (GV Job Monitor).
2. Confirm the scratch cache path exists and has at least 50 GB free.
3. Disable antivirus real-time scanning on the cache and export folders.
4. Restart the Edius Workgroup connector and re-submit the sequence.

### Workgroup bins show as offline on a second seat

Shared bin paths resolve to a drive letter the client cannot see.

1. Map the shared storage using a UNC path rather than a drive letter.
2. Confirm the Workgroup account has read/write ACLs on the share.
3. Refresh the Workgroup connection under Preferences > Workgroup.
4. Reload the project so the bin paths re-resolve.

### 4K timeline playback drops frames on a capable GPU

Dropped frames appear despite sufficient hardware, often after a driver update.

1. Set the render engine to GPU in Preferences > Render.
2. Confirm the project uses the hardware decoder for the source codec.
3. Roll back the GPU driver to the version validated by Grass Valley.
4. Move the render cache to the same NVMe volume as the media.

## FAQ

### Can two editors work on the same sequence simultaneously?

No. Workgroup shares bins and assets across seats, but a sequence is locked to the seat that opened it. The second editor must check the sequence back in or work from a duplicate before editing.

### Why does an imported clip show a different frame rate than the source?

Edius X conforms the clip to the sequence frame rate at playback but preserves the source rate in the bin. Check the sequence preset; a 59.94 project will display 50p clips conformed rather than at native rate.

### Does background rendering consume CPU while editing?

Yes, GV Job Monitor uses spare CPU and GPU cycles during the render. Throttle the queue or schedule exports for idle hours if editing responsiveness matters.

## Notes

Edius, Edius X, Grass Valley, Mync, and GV Job Monitor are trademarks of Grass Valley USA, LLC. Windows is a trademark of Microsoft Corporation. Feature availability and behavior depend on the licensed edition and installed version of Edius X Pro Workgroup.