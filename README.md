# Kekky-Notch

A lightweight, native Windows 11 desktop notch built with Rust and Win32 APIs.

## Phase 1 scope

- Native topmost popup window, centered at the top edge.
- Minimal Win32 rendering bootstrap.
- Release profile optimized for small binaries.
- No WebView2, Electron, React, or browser runtime.

## Requirements

- Windows 11 x64
- Rust stable
- MSVC build tools (Visual Studio Build Tools)

## Build

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release
```

Run:

```powershell
.\target\release\kekky-notch.exe
```

## Current status

This is the Phase 1 window bootstrap. The initial renderer uses Win32 GDI as a temporary bring-up path. Direct2D/DirectComposition, notch expansion, fullscreen detection, telemetry, UI Automation, MCP and Ollama are planned subsequent milestones.

## Performance target

The application has a strict under-30-MB memory budget. This is an acceptance target, not a measured result. Measure private bytes and working set on the target Windows machine before claiming compliance.

## Architecture principles

- Native Windows UI; no embedded browser runtime.
- Screenshot-free-by-default automation using Windows UI Automation.
- Visual inspection only as an explicit request or a controlled fallback.
- Local-first AI through Ollama, with provider abstraction planned.
