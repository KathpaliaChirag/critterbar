// CLAUDE 28-12-26 :: the window for Tidebound. It sits at the BOTTOM of the window
// stack, so it is part of the desktop and your programs cover it. It never
// touches the taskbar or wallpaper, so it runs happily beside Smooth.
//   tidebound            set sail
//   tidebound --quit     leave
//   tidebound preview    write docs/tidebound.png
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use critterbar::canvas::{over, rgb, Canvas};
use critterbar::voyage::{Score, Voyage, SEA};

fn preview() -> Result<(), Box<dyn std::error::Error>> {
    let mut v = Voyage::new(320, 3, Score { gold: 120, fish: 4, serpents: 1 });
    v.barrel = Some(230);
    v.serpent = Some((270, 3));
    v.click(230, SEA);
    for _ in 0..9 {
        v.step();
    }
    let big = v.draw().scaled(3);
    let mut data = Vec::new();
    for p in &big.px {
        let p = over(*p, rgb(0x8ecae6));
        data.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    std::fs::create_dir_all("docs")?;
    let file = std::io::BufWriter::new(std::fs::File::create("docs/tidebound.png")?);
    let mut enc = png::Encoder::new(file, big.w as u32, big.h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&data)?;
    Ok(())
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::cell::RefCell;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::HiDpi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const CLASS: &str = "TideboundWindow";
    const ZOOM: i32 = 3;

    struct Game {
        voyage: Voyage,
        saved: Score,
        at: POINT,
    }

    thread_local! {
        static GAME: RefCell<Option<Game>> = const { RefCell::new(None) };
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn log_file() -> std::path::PathBuf {
        let dir = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Tidebound");
        let _ = std::fs::create_dir_all(&dir);
        dir.join("log.txt")
    }

    fn load() -> Score {
        let text = std::fs::read_to_string(log_file()).unwrap_or_default();
        let mut n = text.split_whitespace().map(|v| v.parse().unwrap_or(0));
        let mut next = || n.next().unwrap_or(0);
        Score { gold: next(), fish: next(), serpents: next() }
    }

    fn paint(hwnd: HWND, big: &Canvas, at: POINT) {
        unsafe {
            let screen = GetDC(null_mut());
            let mem = CreateCompatibleDC(screen);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = big.w;
            info.bmiHeader.biHeight = -big.h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut bits = null_mut();
            let dib = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !dib.is_null() {
                let old = SelectObject(mem, dib);
                std::slice::from_raw_parts_mut(bits as *mut u32, big.px.len()).copy_from_slice(&big.px);
                let size = SIZE { cx: big.w, cy: big.h };
                let from = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
                UpdateLayeredWindow(hwnd, screen, &at, &size, mem, &from, 0, &blend, ULW_ALPHA);
                SelectObject(mem, old);
                DeleteObject(dib);
            }
            DeleteDC(mem);
            ReleaseDC(null_mut(), screen);
        }
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let with = |f: &mut dyn FnMut(&mut Game)| {
            GAME.with(|g| {
                if let Ok(mut g) = g.try_borrow_mut() {
                    if let Some(game) = g.as_mut() {
                        f(game);
                    }
                }
            })
        };
        let x = (l & 0xFFFF) as i16 as i32 / ZOOM;
        let y = (l >> 16 & 0xFFFF) as i16 as i32 / ZOOM;
        match msg {
            WM_TIMER => with(&mut |g| {
                g.voyage.step();
                paint(hwnd, &g.voyage.draw().scaled(ZOOM), g.at);
                if g.voyage.score != g.saved {
                    g.saved = g.voyage.score;
                    let s = g.saved;
                    let _ = std::fs::write(log_file(), format!("{} {} {}", s.gold, s.fish, s.serpents));
                }
            }),
            WM_LBUTTONDOWN => with(&mut |g| g.voyage.click(x, y)),
            WM_RBUTTONUP => {
                let mut leave = false;
                with(&mut |g| leave = g.voyage.on_ship(x, y));
                if leave {
                    DestroyWindow(hwnd);
                }
            }
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_DESTROY => PostQuitMessage(0),
            // Stay underneath everything, even after being clicked.
            WM_WINDOWPOSCHANGING => {
                let p = &mut *(l as *mut WINDOWPOS);
                p.hwndInsertAfter = HWND_BOTTOM;
                p.flags &= !SWP_NOZORDER;
            }
            _ => return DefWindowProcW(hwnd, msg, w, l),
        }
        0
    }

    pub fn run(quit: bool) -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let class = wide(CLASS);
            let other = FindWindowW(class.as_ptr(), null());
            if !other.is_null() {
                if quit {
                    PostMessageW(other, WM_CLOSE, 0, 0);
                    return Ok(());
                }
                return Err("already sailing (use --quit first)".into());
            }
            if quit {
                return Ok(());
            }
            // The work area is the screen minus whatever bar is in use.
            let mut area: RECT = std::mem::zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
            let voyage = Voyage::new((area.right - area.left) / ZOOM, GetTickCount(), load());
            let at = POINT { x: area.left, y: area.bottom - critterbar::voyage::HEIGHT * ZOOM };
            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(wndproc);
            wc.hInstance = instance;
            wc.lpszClassName = class.as_ptr();
            wc.hCursor = LoadCursorW(null_mut(), IDC_HAND);
            RegisterClassW(&wc);
            GAME.with(|g| *g.borrow_mut() = Some(Game { saved: voyage.score, voyage, at }));
            let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let hwnd = CreateWindowExW(ex, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());
            if hwnd.is_null() {
                return Err("could not create the window".into());
            }
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetTimer(hwnd, 1, 50, None);
            let mut m: MSG = std::mem::zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        Ok(())
    }
}

fn main() {
    let arg = std::env::args().nth(1);
    let result = match arg.as_deref() {
        Some("preview") => preview(),
        #[cfg(windows)]
        None => win::run(false),
        #[cfg(windows)]
        Some("--quit") => win::run(true),
        _ => Err("usage: tidebound [preview | --quit]".into()),
    };
    if let Err(e) = result {
        eprintln!("tidebound: {e}");
        std::process::exit(1);
    }
}
