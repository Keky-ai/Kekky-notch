# Kekky-Notch

A lightweight, native Windows 11 desktop notch, written in Rust.

## Workspace architecture

Kekky-Notch is a Cargo workspace. Its first five crates are independently testable and are compiled into one Windows executable:

| Crate | Responsibility |
|---|---|
| kekky-core | Shared UI types and contracts |
| kekky-platform-windows | Win32 window lifecycle, input and hit-testing events |
| kekky-renderer | Native GDI rendering backend for the shell milestone |
| kekky-ui-shell | Notch states, navigation and view model |
| kekky-desktop | Composition root and executable |

## Current milestone

The interactive shell provides:

- A top-centred, topmost compact notch.
- Rounded window region.
- Hover-to-expand and mouse-leave auto-collapse.
- Click-to-pin and close controls.
- Home, System, AI Agent and Tools navigation.
- Escape-to-collapse.
- No browser runtime and no additional background process.

The renderer is deliberately isolated. This milestone uses native GDI drawing and a rounded Win32 window region to validate interaction and modular boundaries. Direct2D/DirectComposition is a subsequent renderer backend milestone; it is not claimed as implemented yet.

System telemetry, Ollama, MCP, UI Automation and widgets are not implemented in this milestone. Their tabs currently identify those planned components rather than displaying fabricated data.

## Requirements

- Windows 11 x64
- Rust stable
- MSVC build tools (Visual Studio Build Tools)

## Build and run

    cargo run --release -p kekky-desktop

## Test

    cargo test --workspace
    cargo check --workspace --target x86_64-pc-windows-msvc
    cargo build --release -p kekky-desktop --target x86_64-pc-windows-msvc

## Memory target

The under-30-MB application target remains an acceptance criterion, not a measured result. Profile private bytes and working set on real Windows hardware. The Ollama runtime and model are excluded from the desktop application's own process budget.
