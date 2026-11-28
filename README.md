<h1 align="center">Webex Desktop Pro - Native Meeting and Messaging Client on Windows 10/11</h1>

<p align="center"><i>A Windows desktop client for Webex meetings, calls, and team messaging with screen sharing, recording, and whiteboarding. This page documents system requirements, configuration paths, shortcuts, CLI flags, and fixes for administrators and power users rolling it out across managed fleets.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2ea44f?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Webex Desktop Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zhu-barnes1.github.io/webex-desktop-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Webex Desktop Pro is the native Windows front end for Webex meetings, one-to-one calls, and team spaces, purpose-built to avoid the browser tab tax during long sessions. It handles scheduling, join flows, and in-meeting collaboration from a single signed-in process.

### What It Does

The app joins meetings by link, meeting number, or calendar entry; starts instant Personal Room sessions; and shares screens or application windows at selectable frame rates. Recording saves locally or to the cloud depending on tenant policy, and whiteboards persist across the session for later export.

### Who It Is For

Remote and hybrid teams on managed Windows 10/11 endpoints, IT admins who need to script installs and pin settings, and power users who want deterministic behavior from the tray, the scheduler, and the CLI rather than a browser prompt chain.

### What Ships in the Build

The installer bundles the meeting client, the messaging pane, the virtual background driver, and a helper binary (`WebexProCli.exe`) for silent joins and diagnostics. A separate MSI is available for GPO and Intune deployment.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz or better |
| RAM | 4 GB | 8 GB |
| GPU or display | 1366x768, no hardware accel | 1920x1080, GPU with hardware video decode |
| Storage | 500 MB free | 2 GB free for local recording scratch |
| Network (product-specific) | 3 Mbps up/down symmetric | 8 Mbps symmetric with under 150 ms RTT |

## Key Features

* **Native meeting join** , opens links from mail or chat directly into the app without a browser handoff.
* **Screen and window share** , transmits a full display, a single window, or a selected region at up to 30 fps.
* **Local and cloud recording** , writes MP4 locally or uploads to the tenant per policy, with a configurable scratch path.
* **Whiteboarding** , creates persistent boards that export to PDF or PNG at the end of a session.
* **Desktop scheduler** , books one-off or recurring sessions and pushes invites to the signed-in calendar.
* **Team messaging pane** , reads and posts in spaces without switching to the web client.
* **Auto-update channels** , selects between stable and slow rings through policy or settings.
* **Headless CLI helper** , joins a room, mutes on entry, and reports exit codes for scripts and logon tasks.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\WebexPro\cache` | Meeting cache, thumbnails, and transient whiteboard drafts |
| `%APPDATA%\WebexPro\config.json` | Per-user settings, keybinds, and last-used join preferences |
| `%APPDATA%\WebexPro\logs` | Rolling debug logs, 10 files of 5 MB by default |
| `%PROGRAMDATA%\WebexPro\policy.json` | Machine-wide policy overrides applied before user settings |
| `%LOCALAPPDATA%\WebexPro\recordings` | Default scratch folder for local recording segments |
| `%PROGRAMDATA%\WebexPro\updates` | Staged installer payloads for the auto-update channel |

| Setting | Default | Notes |
| --- | --- | --- |
| `autoStart` | `false` | Launch at sign-in and minimize to tray |
| `updateChannel` | `stable` | `stable` or `slow`; policy can pin either |
| `logLevel` | `info` | `trace`, `debug`, `info`, `warn`, `error` |
| `muteOnJoin` | `true` | Applies to meetings and Personal Room calls |
| `telemetry` | `basic` | `off`, `basic`, or `full`; overridden by policy |
| `recordingPath` | `%LOCALAPPDATA%\WebexPro\recordings` | Redirect to a fast or network-backed volume |
| `defaultShareFps` | `15` | `5`, `15`, or `30`; 30 requires GPU decode |

## Mode Comparison

| Mode | Join latency (typ.) | CPU use (idle call) | Bandwidth (720p share) | When to pick |
| --- | --- | --- | --- | --- |
| Desktop app, hardware decode | 1.2 s | 4 to 7% | 1.2 Mbps | Daily driver on modern Windows 11 hardware |
| Desktop app, software decode | 1.8 s | 12 to 18% | 1.4 Mbps | Older GPUs or VDI without passthrough |
| Browser (web client) | 3.5 s | 15 to 25% | 1.5 Mbps | One-off guest joins, no install rights |
| CLI headless join | 0.8 s | 3 to 5% | n/a (audio only) | Scripted dial-in and logon tasks |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Mute or unmute microphone | `Ctrl+Shift+M` |
| Toggle camera | `Ctrl+Shift+V` |
| Start or stop screen share | `Ctrl+Shift+S` |
| Start or stop recording | `Ctrl+Shift+R` |
| Open whiteboard | `Ctrl+Shift+W` |
| Raise or lower hand | `Ctrl+Shift+H` |
| Open chat pane in meeting | `Ctrl+Shift+C` |
| Leave meeting | `Ctrl+Shift+Q` |
| Minimize to tray | `Ctrl+Shift+D` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--join` | meeting number or URL | Joins a room directly and skips the hub |
| `--mute` | none | Starts the session with the microphone muted |
| `--camera-off` | none | Starts with the camera disabled |
| `--record` | path | Records the session to the given local path |
| `--profile` | profile name | Loads an alternate settings profile |
| `--silent` | none | Suppresses the UI; use with `--join` for scripts |
| `--loglevel` | `trace`, `debug`, `info`, `warn`, `error` | Overrides file log level for the run |
| `--no-update` | none | Skips the update check for this invocation |

```bash
WebexProCli.exe --join 123456789 --mute --camera-off --silent --loglevel info
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Joined and left cleanly |
| `1` | Invalid argument or malformed join target |
| `2` | Authentication or token failure |
| `3` | Network unreachable or TLS handshake failed |
| `4` | Session ended by policy or host |

## Troubleshooting

### Screen share shows a black frame on Windows 11

The share renders but remote participants see black, usually after a GPU driver update or on hybrid-graphics laptops.

1. Open settings and set `defaultShareFps` to `15` to rule out a decode issue.
2. In Windows Settings, Graphics, force Webex Desktop Pro to the integrated GPU and retest.
3. Confirm the app has Screen Recording rights under Privacy and security, then sign out and back in.
4. If the issue persists, launch with `--loglevel debug`, reproduce, and inspect `%APPDATA%\WebexPro\logs` for capture errors.

### Silent CLI join exits with code 2

Scheduled joins fail authentication because the stored token expired or the profile is not signed in.

1. Run the GUI once, sign in, and confirm `%APPDATA%\WebexPro\config.json` updated.
2. Re-run the script under the same Windows user account, not a service context.
3. Pass an explicit `--profile` matching a signed-in profile.
4. Check that `policy.json` does not force a re-auth interval shorter than your task schedule.

### Recording stops early or writes zero-byte files

Local recording halts mid-session, typically when the scratch path sits on a full or redirected volume.

1. Verify free space on the drive hosting `recordingPath`.
2. Point `recordingPath` to a local NTFS volume rather than a mapped or OneDrive-synced folder.
3. Confirm antivirus exclusions cover `%LOCALAPPDATA%\WebexPro\recordings`.
4. Retest with a short session and check the log for write or permission errors.

### Tray icon missing after boot and auto-start does not fire

The app starts minimized but the tray icon and background process never appear.

1. Confirm `autoStart` is `true` in `config.json` and not overridden by `policy.json`.
2. Check Task Manager, Startup apps, and enable Webex Desktop Pro if disabled.
3. Remove stale entries from `%APPDATA%\WebexPro\cache` and restart the app.
4. Verify no group policy blocks tray apps in the notification area.

## FAQ

### Can the CLI join a meeting without any interactive sign-in?

Yes, provided a profile has already been authenticated on that Windows account and silent mode is enabled. Fresh machines still need one GUI sign-in first, after which `WebexProCli.exe --profile <name> --join ... --silent` works unattended.

### Does local recording upload automatically to the tenant?

Only when tenant policy enables cloud recording. By default, local recordings stay in `recordingPath` and are never uploaded; admins can force cloud capture through `policy.json` on managed devices.

### How do I force the slow update ring across a whole fleet?

Set `updateChannel` to `slow` in `%PROGRAMDATA%\WebexPro\policy.json`, which takes precedence over per-user settings. Devices then only receive builds promoted to the slow ring, up to your defined delay window.

## Notes

Webex and Webex Meetings are trademarks of Cisco Systems, Inc. Webex Desktop Pro is an independent Windows client and is not affiliated with, endorsed by, or sponsored by Cisco. Product names, paths, and flags reflect current release behavior and may change between versions.