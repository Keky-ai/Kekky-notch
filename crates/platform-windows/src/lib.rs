use std::{
    cell::{Cell, RefCell},
    mem::size_of,
};

use kekky_core::WindowDimensions;
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, CreateRoundRectRgn, DeleteObject, EndPaint, InvalidateRect, SetWindowRgn,
            HGDIOBJ, HRGN, PAINTSTRUCT,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW,
                GetSystemMetrics, LoadCursorW, PostQuitMessage, RegisterClassW, SetWindowPos,
                ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, IDC_ARROW, MSG,
                SM_CXSCREEN, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_SHOWNORMAL, WM_DESTROY, WM_KEYDOWN,
                WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
                WS_POPUP,
            },
        },
    },
};

const WINDOW_CLASS: &str = "KekkyNotchNativeWindow";
const WM_MOUSELEAVE: u32 = 0x02A3;

thread_local! {
    static CLIENT: RefCell<Option<Box<dyn WindowClient>>> = RefCell::new(None);
    static TRACKING_MOUSE_LEAVE: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Copy)]
pub struct PaintSurface {
    pub hdc: windows::Win32::Graphics::Gdi::HDC,
    pub width: i32,
    pub height: i32,
}

pub trait WindowClient {
    fn dimensions(&self) -> WindowDimensions;
    fn paint(&mut self, surface: PaintSurface);
    fn pointer_move(&mut self, x: i32, y: i32);
    fn pointer_leave(&mut self);
    fn left_click(&mut self, x: i32, y: i32);
    fn key_down(&mut self, key: u32);
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn current_dimensions() -> WindowDimensions {
    CLIENT.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|client| client.dimensions())
            .unwrap_or(WindowDimensions {
                width: 248,
                height: 36,
            })
    })
}

fn apply_window_shape(hwnd: HWND, dimensions: WindowDimensions) {
    unsafe {
        let region: HRGN =
            CreateRoundRectRgn(0, 0, dimensions.width + 1, dimensions.height + 1, 34, 34);
        if !region.is_invalid() {
            let result = SetWindowRgn(hwnd, Some(region), true);
            if result == 0 {
                let _ = DeleteObject(HGDIOBJ(region.0));
            }
        }
    }
}

fn refresh_window(hwnd: HWND, previous: WindowDimensions) {
    let dimensions = current_dimensions();

    if dimensions != previous {
        unsafe {
            let screen_width = GetSystemMetrics(SM_CXSCREEN);
            let x = (screen_width - dimensions.width) / 2;
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                0,
                dimensions.width,
                dimensions.height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        apply_window_shape(hwnd, dimensions);
    }

    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

fn mouse_coordinates(lparam: LPARAM) -> (i32, i32) {
    let packed = lparam.0 as u32;
    let x = (packed as u16 as i16) as i32;
    let y = ((packed >> 16) as u16 as i16) as i32;
    (x, y)
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut rect = windows::Win32::Foundation::RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);

            CLIENT.with(|slot| {
                if let Some(client) = slot.borrow_mut().as_mut() {
                    client.paint(PaintSurface {
                        hdc,
                        width: rect.right - rect.left,
                        height: rect.bottom - rect.top,
                    });
                }
            });

            EndPaint(hwnd, &paint);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let should_track = TRACKING_MOUSE_LEAVE.with(|tracking| {
                if tracking.get() {
                    false
                } else {
                    tracking.set(true);
                    true
                }
            });

            if should_track {
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tracking);
            }

            let previous = current_dimensions();
            let (x, y) = mouse_coordinates(lparam);
            CLIENT.with(|slot| {
                if let Some(client) = slot.borrow_mut().as_mut() {
                    client.pointer_move(x, y);
                }
            });
            refresh_window(hwnd, previous);
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            TRACKING_MOUSE_LEAVE.with(|tracking| tracking.set(false));
            let previous = current_dimensions();
            CLIENT.with(|slot| {
                if let Some(client) = slot.borrow_mut().as_mut() {
                    client.pointer_leave();
                }
            });
            refresh_window(hwnd, previous);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let previous = current_dimensions();
            let (x, y) = mouse_coordinates(lparam);
            CLIENT.with(|slot| {
                if let Some(client) = slot.borrow_mut().as_mut() {
                    client.left_click(x, y);
                }
            });
            refresh_window(hwnd, previous);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let previous = current_dimensions();
            CLIENT.with(|slot| {
                if let Some(client) = slot.borrow_mut().as_mut() {
                    client.key_down(wparam.0 as u32);
                }
            });
            refresh_window(hwnd, previous);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

pub fn run<C: WindowClient + 'static>(client: C) -> windows::core::Result<()> {
    CLIENT.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(client));
    });

    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class_name = wide(WINDOW_CLASS);
        let title = wide("Kekky-Notch");

        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hCursor: cursor,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };

        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::new(
                windows::core::HRESULT(0x8000_4005u32 as i32),
                "RegisterClassW failed",
            ));
        }

        let dimensions = current_dimensions();
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            (screen_width - dimensions.width) / 2,
            0,
            dimensions.width,
            dimensions.height,
            None,
            None,
            Some(instance.into()),
            None,
        )?;

        apply_window_shape(hwnd, dimensions);
        ShowWindow(hwnd, SW_SHOWNORMAL);

        let mut message = MSG::default();
        loop {
            let status = GetMessageW(&mut message, None, 0, 0);
            if status.0 <= 0 {
                break;
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }

    CLIENT.with(|slot| {
        slot.borrow_mut().take();
    });
    TRACKING_MOUSE_LEAVE.with(|tracking| tracking.set(false));

    Ok(())
}
