#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::mem::size_of;
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{CreateSolidBrush, FillRect, GetStockObject, HBRUSH, HDC, HGDIOBJ, BLACK_BRUSH, PAINTSTRUCT, Rectangle, SelectObject, WHITE_BRUSH, BeginPaint, EndPaint, DeleteObject},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, LoadCursorW,
            PostQuitMessage, RegisterClassW, ShowWindow, TranslateMessage, CS_HREDRAW,
            CS_VREDRAW, CW_USEDEFAULT, IDC_ARROW, MSG, SW_SHOWNORMAL, WM_DESTROY,
            WM_PAINT, WNDCLASSW, WS_EX_TOPMOST, WS_POPUP,
        },
    },
};

const WIDTH: i32 = 380;
const HEIGHT: i32 = 32;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc: HDC = BeginPaint(hwnd, &mut ps);
        let rect = windows::Win32::Foundation::RECT {
            left: 0, top: 0, right: WIDTH, bottom: HEIGHT,
        };
        let brush = CreateSolidBrush(windows::Win32::Graphics::Gdi::COLORREF(0x001B1917));
        FillRect(hdc, &rect, brush);
        DeleteObject(HGDIOBJ(brush.0));
        EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

fn main() -> windows::core::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class_name = wide("KekkyNotchWindow");
        let title = wide("Kekky-Notch");

        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            hCursor: cursor,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH((BLACK_BRUSH.0)),
            ..Default::default()
        };
        RegisterClassW(&class);

        let screen_width = windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics(
            windows::Win32::UI::WindowsAndMessaging::SM_CXSCREEN,
        );

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            (screen_width - WIDTH) / 2,
            0,
            WIDTH,
            HEIGHT,
            None,
            None,
            instance,
            None,
        );

        ShowWindow(hwnd, SW_SHOWNORMAL);

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).into() {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}
