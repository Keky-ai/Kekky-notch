# Component boundaries

## Dependency direction

kekky-desktop
  -> kekky-core
  -> kekky-platform-windows -> kekky-core
  -> kekky-renderer -> kekky-platform-windows + kekky-core + kekky-ui-shell
  -> kekky-ui-shell -> kekky-core

No lower-level crate depends on the desktop executable.

## Contracts

- Core owns stable shared types only. It must not depend on Win32 or AI SDKs.
- Platform owns HWND lifetime, message dispatch, pointer/keyboard events and window shape. It exposes a small WindowClient interface.
- Renderer converts a view model into pixels. Its backend can be replaced without changing UI state logic.
- UI Shell owns interaction state, layout dimensions and tab view models. It must not call Win32 APIs.
- Desktop wires the components together and owns process startup.

## Future crates

Telemetry, perception, automation, agent orchestration, provider adapters, MCP, settings and widgets will be added only when their interfaces and acceptance tests are defined. They must not be loaded or polled when their functionality is inactive.

## Memory discipline

A crate is a compile-time boundary, not a separate process. Keep one UI process, avoid background polling by default, and measure the integrated release executable on Windows.
