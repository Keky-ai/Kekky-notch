use kekky_core::{Tab, WindowDimensions};

const COLLAPSED: WindowDimensions = WindowDimensions {
    width: 248,
    height: 36,
};
const EXPANDED: WindowDimensions = WindowDimensions {
    width: 520,
    height: 292,
};
const ESCAPE: u32 = 0x1B;

#[derive(Clone, Copy, Debug)]
pub struct ViewModel {
    pub expanded: bool,
    pub pinned: bool,
    pub active_tab: Tab,
    pub heading: &'static str,
    pub line_one: &'static str,
    pub line_two: &'static str,
}

#[derive(Debug, Default)]
pub struct UiShell {
    expanded: bool,
    pinned: bool,
    active_tab: Tab,
}

impl UiShell {
    pub fn dimensions(&self) -> WindowDimensions {
        if self.expanded {
            EXPANDED
        } else {
            COLLAPSED
        }
    }

    pub fn pointer_enter(&mut self) {
        self.expanded = true;
    }

    pub fn pointer_leave(&mut self) {
        if !self.pinned {
            self.expanded = false;
        }
    }

    pub fn click(&mut self, x: i32, y: i32) {
        if !self.expanded {
            self.expanded = true;
            self.pinned = true;
            return;
        }

        if y <= 50 && x >= EXPANDED.width - 58 {
            self.expanded = false;
            self.pinned = false;
            return;
        }

        if y <= 50 && x >= EXPANDED.width - 116 {
            self.pinned = !self.pinned;
            return;
        }

        if y <= 50 && x < 180 {
            self.pinned = !self.pinned;
            return;
        }

        if (60..=106).contains(&y) && x >= 20 && x < EXPANDED.width - 20 {
            let tab_width = (EXPANDED.width - 64) / 4;
            let index = ((x - 20) / (tab_width + 8)).clamp(0, 3) as usize;
            self.active_tab = Tab::from_index(index);
        }
    }

    pub fn key_down(&mut self, key: u32) {
        if key == ESCAPE {
            self.expanded = false;
            self.pinned = false;
        }
    }

    pub fn view(&self) -> ViewModel {
        let (heading, line_one, line_two) = match self.active_tab {
            Tab::Home => (
                "YOUR DESKTOP, AT A GLANCE",
                "Kekky-Notch is now an interactive native shell.",
                "System metrics and quick tools will arrive as separate modules.",
            ),
            Tab::System => (
                "SYSTEM MONITOR",
                "CPU, memory, GPU and network telemetry are not wired yet.",
                "The telemetry crate will be developed and tested independently.",
            ),
            Tab::Assistant => (
                "PERSONAL AI ASSISTANT",
                "The local agent and provider router are not wired yet.",
                "Windows UI Automation will be the default perception path.",
            ),
            Tab::Tools => (
                "QUICK TOOLS",
                "Timer, clipboard and media modules are not wired yet.",
                "Each widget will remain an independently testable module.",
            ),
        };

        ViewModel {
            expanded: self.expanded,
            pinned: self.pinned,
            active_tab: self.active_tab,
            heading,
            line_one,
            line_two,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_expands_and_leave_collapses_unpinned_shell() {
        let mut ui = UiShell::default();
        assert_eq!(ui.dimensions(), COLLAPSED);
        ui.pointer_enter();
        assert_eq!(ui.dimensions(), EXPANDED);
        ui.pointer_leave();
        assert_eq!(ui.dimensions(), COLLAPSED);
    }

    #[test]
    fn click_pins_shell_until_close_or_escape() {
        let mut ui = UiShell::default();
        ui.click(30, 12);
        assert!(ui.view().expanded);
        assert!(ui.view().pinned);
        ui.pointer_leave();
        assert!(ui.view().expanded);
        ui.key_down(ESCAPE);
        assert!(!ui.view().expanded);
        assert!(!ui.view().pinned);
    }

    #[test]
    fn clicking_navigation_changes_active_tab() {
        let mut ui = UiShell::default();
        ui.pointer_enter();
        ui.click(20 + 2 * 122 + 10, 80);
        assert_eq!(ui.view().active_tab, Tab::Assistant);
    }
}
