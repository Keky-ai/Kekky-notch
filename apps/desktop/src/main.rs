#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kekky_core::WindowDimensions;
use kekky_platform_windows::{run, PaintSurface, WindowClient};
use kekky_renderer::Renderer;
use kekky_ui_shell::UiShell;

struct DesktopApp {
    ui: UiShell,
    renderer: Renderer,
}

impl Default for DesktopApp {
    fn default() -> Self {
        Self {
            ui: UiShell::default(),
            renderer: Renderer,
        }
    }
}

impl WindowClient for DesktopApp {
    fn dimensions(&self) -> WindowDimensions {
        self.ui.dimensions()
    }

    fn paint(&mut self, surface: PaintSurface) {
        self.renderer.draw(surface, &self.ui.view());
    }

    fn pointer_move(&mut self, _x: i32, _y: i32) {
        self.ui.pointer_enter();
    }

    fn pointer_leave(&mut self) {
        self.ui.pointer_leave();
    }

    fn left_click(&mut self, x: i32, y: i32) {
        self.ui.click(x, y);
    }

    fn key_down(&mut self, key: u32) {
        self.ui.key_down(key);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run(DesktopApp::default())?;
    Ok(())
}
