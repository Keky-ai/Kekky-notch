use kekky_core::Tab;
use kekky_platform_windows::PaintSurface;
use kekky_ui_shell::ViewModel;
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{COLORREF, RECT},
        Graphics::Gdi::{
            CreateRoundRectRgn, CreateSolidBrush, DeleteObject, DrawTextW, FillRgn, GetStockObject,
            SelectObject, SetBkMode, SetTextColor, DEFAULT_GUI_FONT, DT_CENTER, DT_LEFT,
            DT_SINGLELINE, DT_VCENTER, HGDIOBJ, TRANSPARENT,
        },
    },
};

pub struct Renderer;

fn color(red: u32, green: u32, blue: u32) -> COLORREF {
    COLORREF(red | (green << 8) | (blue << 16))
}

fn fill_rounded(surface: PaintSurface, rect: RECT, radius: i32, shade: COLORREF) {
    unsafe {
        let region =
            CreateRoundRectRgn(rect.left, rect.top, rect.right, rect.bottom, radius, radius);
        let brush = CreateSolidBrush(shade);
        if !region.is_invalid() && !brush.is_invalid() {
            FillRgn(surface.hdc, region, brush);
        }
        if !region.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(region.0));
        }
        if !brush.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(brush.0));
        }
    }
}

fn text(surface: PaintSurface, value: &str, rect: RECT, shade: COLORREF, centered: bool) {
    let encoded: Vec<u16> = value.encode_utf16().collect();
    let flags = DT_SINGLELINE | DT_VCENTER | if centered { DT_CENTER } else { DT_LEFT };

    unsafe {
        let old_font = SelectObject(surface.hdc, GetStockObject(DEFAULT_GUI_FONT));
        let _ = SetBkMode(surface.hdc, TRANSPARENT);
        let _ = SetTextColor(surface.hdc, shade);
        let mut bounds = rect;
        DrawTextW(
            surface.hdc,
            PCWSTR(encoded.as_ptr()),
            encoded.len() as i32,
            &mut bounds,
            flags,
        );
        let _ = SelectObject(surface.hdc, old_font);
    }
}

fn tab_index(tab: Tab) -> usize {
    match tab {
        Tab::Home => 0,
        Tab::System => 1,
        Tab::Assistant => 2,
        Tab::Tools => 3,
    }
}

impl Renderer {
    pub fn draw(&self, surface: PaintSurface, view: &ViewModel) {
        let background = color(20, 21, 25);
        let panel = color(31, 33, 39);
        let selected = color(48, 53, 64);
        let white = color(242, 244, 248);
        let muted = color(155, 161, 174);
        let accent = color(105, 220, 165);

        fill_rounded(
            surface,
            RECT {
                left: 0,
                top: 0,
                right: surface.width,
                bottom: surface.height,
            },
            32,
            background,
        );

        if !view.expanded {
            text(
                surface,
                "KEKKY",
                RECT {
                    left: 22,
                    top: 0,
                    right: 112,
                    bottom: surface.height,
                },
                white,
                false,
            );
            text(
                surface,
                "HOVER TO OPEN",
                RECT {
                    left: 112,
                    top: 0,
                    right: surface.width - 22,
                    bottom: surface.height,
                },
                muted,
                true,
            );
            fill_rounded(
                surface,
                RECT {
                    left: surface.width - 15,
                    top: 15,
                    right: surface.width - 9,
                    bottom: 21,
                },
                8,
                accent,
            );
            return;
        }

        text(
            surface,
            "KEKKY-NOTCH",
            RECT {
                left: 24,
                top: 12,
                right: 220,
                bottom: 46,
            },
            white,
            false,
        );
        text(
            surface,
            if view.pinned { "PINNED" } else { "AUTO-HIDE" },
            RECT {
                left: surface.width - 178,
                top: 12,
                right: surface.width - 112,
                bottom: 46,
            },
            muted,
            true,
        );
        text(
            surface,
            "PIN",
            RECT {
                left: surface.width - 108,
                top: 12,
                right: surface.width - 60,
                bottom: 46,
            },
            accent,
            true,
        );
        text(
            surface,
            "X",
            RECT {
                left: surface.width - 54,
                top: 12,
                right: surface.width - 22,
                bottom: 46,
            },
            muted,
            true,
        );

        let nav_left = 20;
        let nav_top = 60;
        let nav_height = 42;
        let nav_width = (surface.width - 40 - 24) / 4;
        for (index, tab) in Tab::ALL.iter().enumerate() {
            let left = nav_left + index as i32 * (nav_width + 8);
            let rect = RECT {
                left,
                top: nav_top,
                right: left + nav_width,
                bottom: nav_top + nav_height,
            };
            fill_rounded(
                surface,
                rect,
                12,
                if tab_index(*tab) == tab_index(view.active_tab) {
                    selected
                } else {
                    panel
                },
            );
            text(
                surface,
                tab.label(),
                RECT {
                    left: rect.left + 4,
                    top: rect.top,
                    right: rect.right - 4,
                    bottom: rect.bottom,
                },
                if tab_index(*tab) == tab_index(view.active_tab) {
                    white
                } else {
                    muted
                },
                true,
            );
        }

        fill_rounded(
            surface,
            RECT {
                left: 20,
                top: 116,
                right: surface.width - 20,
                bottom: surface.height - 36,
            },
            16,
            panel,
        );
        text(
            surface,
            view.heading,
            RECT {
                left: 40,
                top: 132,
                right: surface.width - 40,
                bottom: 164,
            },
            white,
            false,
        );
        text(
            surface,
            view.line_one,
            RECT {
                left: 40,
                top: 174,
                right: surface.width - 40,
                bottom: 202,
            },
            muted,
            false,
        );
        text(
            surface,
            view.line_two,
            RECT {
                left: 40,
                top: 208,
                right: surface.width - 40,
                bottom: 236,
            },
            muted,
            false,
        );
        text(
            surface,
            "PHASE 1  |  INTERACTIVE SHELL",
            RECT {
                left: 24,
                top: surface.height - 30,
                right: surface.width - 24,
                bottom: surface.height - 6,
            },
            accent,
            false,
        );
    }
}
