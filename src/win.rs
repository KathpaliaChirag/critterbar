// CLAUDE 28-12-26 :: every Win32 call lives in this file.
// The window is "layered": we hand Windows a whole picture with per-pixel alpha
// about 20 times a second. Fully transparent pixels let clicks fall through, so
// the character's walking strip never blocks the app underneath.
use critterbar::art::{self, Theme};
use critterbar::canvas::{over, Canvas};
use critterbar::layout::{self, Frame, Status, Target, Zone, BAR, SKY, TOTAL};
use critterbar::roam::{Platform, Roamer, World};
use critterbar::scene;
use std::cell::RefCell;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::SystemInformation::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const CLASS: &str = "CritterBarWindow";
const PET_CLASS: &str = "CritterBarPet";
/// Screen pixels per sprite pixel for the roaming character.
const PET_ZOOM: i32 = 4;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Where settings and "how things were before" are kept.
fn data_dir() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("CritterBar");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn load_theme() -> Theme {
    std::fs::read_to_string(data_dir().join("theme.txt")).ok().and_then(|s| Theme::from_key(&s)).unwrap_or(Theme(0))
}

fn running() -> HWND {
    unsafe { FindWindowW(wide(CLASS).as_ptr(), null()) }
}

// ---------------------------------------------------------------- the taskbar

fn taskbars() -> Vec<HWND> {
    let mut found = vec![];
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let class = wide(class);
        let mut h: HWND = null_mut();
        loop {
            h = unsafe { FindWindowExW(null_mut(), h, class.as_ptr(), null()) };
            if h.is_null() {
                break;
            }
            found.push(h);
        }
    }
    found
}

fn appbar_data(hwnd: HWND) -> APPBARDATA {
    let mut d: APPBARDATA = unsafe { std::mem::zeroed() };
    d.cbSize = size_of::<APPBARDATA>() as u32;
    d.hWnd = hwnd;
    d
}

fn set_taskbar_state(state: u32) {
    if let Some(tray) = taskbars().first() {
        let mut d = appbar_data(*tray);
        d.lParam = state as LPARAM;
        unsafe { SHAppBarMessage(ABM_SETSTATE, &mut d) };
    }
}

// CLAUDE 28-12-26 :: hiding the taskbar window is not enough, its space stays
// reserved. So we also switch it to auto-hide, after writing the old setting to
// a file. That file is how --restore knows what "normal" was, even after a crash.
fn hide_taskbar() {
    let note = data_dir().join("taskbar.state");
    if !note.exists() {
        let mut d = appbar_data(null_mut());
        let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) };
        let _ = std::fs::write(&note, state.to_string());
    }
    set_taskbar_state(ABS_AUTOHIDE);
    for t in taskbars() {
        unsafe { ShowWindow(t, SW_HIDE) };
    }
}

fn restore_taskbar() {
    let note = data_dir().join("taskbar.state");
    let Ok(old) = std::fs::read_to_string(&note) else { return };
    for t in taskbars() {
        unsafe { ShowWindow(t, SW_SHOWNOACTIVATE) };
    }
    set_taskbar_state(old.trim().parse().unwrap_or(0));
    let _ = std::fs::remove_file(note);
}

// CLAUDE 28-12-26 :: the failsafe. A second copy of us does nothing but wait for
// the bar's process to end, for any reason, then puts the taskbar back.
fn guard(pid: u32) {
    unsafe {
        let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !p.is_null() {
            WaitForSingleObject(p, INFINITE);
            CloseHandle(p);
        }
    }
    restore_taskbar();
}

// ------------------------------------------------------------------ open apps

struct App {
    hwnd: HWND,
    icon: HICON,
}

unsafe extern "system" fn collect(hwnd: HWND, out: LPARAM) -> BOOL {
    let list = &mut *(out as *mut Vec<HWND>);
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    let mut cloaked = 0u32;
    DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, &mut cloaked as *mut _ as _, 4);
    // The same rule of thumb Windows uses for what earns a taskbar button.
    let listed = IsWindowVisible(hwnd) != 0
        && cloaked == 0
        && GetWindowTextLengthW(hwnd) > 0
        && ex & WS_EX_TOOLWINDOW == 0
        && (GetWindow(hwnd, GW_OWNER).is_null() || ex & WS_EX_APPWINDOW != 0);
    if listed {
        list.push(hwnd);
    }
    1
}

fn icon_of(hwnd: HWND) -> HICON {
    let mut got: usize = 0;
    unsafe {
        // A hung program must not freeze the bar, hence the timeout.
        SendMessageTimeoutW(hwnd, WM_GETICON, ICON_BIG as usize, 0, SMTO_ABORTIFHUNG, 40, &mut got);
        if got == 0 {
            got = GetClassLongPtrW(hwnd, GCLP_HICON);
        }
        if got == 0 {
            got = LoadIconW(null_mut(), IDI_APPLICATION) as usize;
        }
    }
    got as HICON
}

// CLAUDE 28-12-26 :: EnumWindows returns front-to-back order, which would make
// buttons jump around. Keep the old order and add newcomers at the end.
fn refresh_apps(apps: &mut Vec<App>) {
    let mut now: Vec<HWND> = vec![];
    unsafe { EnumWindows(Some(collect), &mut now as *mut _ as LPARAM) };
    apps.retain(|a| now.contains(&a.hwnd));
    for h in now {
        if !apps.iter().any(|a| a.hwnd == h) {
            apps.push(App { hwnd: h, icon: icon_of(h) });
        }
    }
}

// -------------------------------------------------------------------- readouts

#[derive(Default)]
struct Cpu {
    idle: u64,
    total: u64,
}

impl Cpu {
    fn percent(&mut self) -> u32 {
        let ft = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut i, mut k, mut u) = (z, z, z);
        unsafe { GetSystemTimes(&mut i, &mut k, &mut u) };
        let (idle, total) = (ft(i), ft(k) + ft(u)); // kernel time includes idle
        let (di, dt) = (idle.saturating_sub(self.idle), total.saturating_sub(self.total));
        (self.idle, self.total) = (idle, total);
        (di * 100).checked_div(dt).map_or(0, |busy| 100u64.saturating_sub(busy) as u32)
    }
}

fn status(cpu: &mut Cpu) -> Status {
    unsafe {
        let mut t: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut t);
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        GlobalMemoryStatusEx(&mut m);
        let mut p: SYSTEM_POWER_STATUS = std::mem::zeroed();
        GetSystemPowerStatus(&mut p);
        let day = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"][t.wDayOfWeek as usize % 7];
        Status {
            time: format!("{:02}:{:02}", t.wHour, t.wMinute),
            date: format!("{day} {}", t.wDay),
            cpu: cpu.percent(),
            ram: m.dwMemoryLoad,
            battery: (p.BatteryLifePercent <= 100).then_some(p.BatteryLifePercent as u32),
        }
    }
}

fn idle_ms() -> u64 {
    unsafe {
        let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        GetLastInputInfo(&mut i);
        GetTickCount().wrapping_sub(i.dwTime) as u64
    }
}

// -------------------------------------------------------------- desktop icons

// CLAUDE 28-12-26 :: the desktop is a list view owned by Explorer. To ask where
// an icon is, the answer has to be written into Explorer's memory, so we borrow a
// few bytes there, ask, and read them back. We only read; no icon is moved.
fn icon_list() -> HWND {
    unsafe {
        let view = wide("SHELLDLL_DefView");
        let mut host = FindWindowW(wide("Progman").as_ptr(), null());
        let mut def = FindWindowExW(host, null_mut(), view.as_ptr(), null());
        // With some wallpaper settings the view lives under a WorkerW instead.
        let worker = wide("WorkerW");
        host = null_mut();
        while def.is_null() {
            host = FindWindowExW(null_mut(), host, worker.as_ptr(), null());
            if host.is_null() {
                return null_mut();
            }
            def = FindWindowExW(host, null_mut(), view.as_ptr(), null());
        }
        FindWindowExW(def, null_mut(), wide("SysListView32").as_ptr(), null())
    }
}

fn icons() -> Vec<Platform> {
    const COUNT: u32 = 0x1004; // LVM_GETITEMCOUNT
    const RECT_OF: u32 = 0x100E; // LVM_GETITEMRECT
    let mut found = vec![];
    let list = icon_list();
    if list.is_null() {
        return found;
    }
    let ask = |msg, w: usize, l: isize| unsafe {
        let mut out = 0usize;
        (SendMessageTimeoutW(list, msg, w, l, SMTO_ABORTIFHUNG, 100, &mut out) != 0).then_some(out)
    };
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(list, &mut pid);
        let process = OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_READ | PROCESS_VM_WRITE, 0, pid);
        if process.is_null() {
            return found;
        }
        let size = size_of::<RECT>();
        let remote = VirtualAllocEx(process, null(), size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if !remote.is_null() {
            let mut origin = POINT { x: 0, y: 0 };
            ClientToScreen(list, &mut origin);
            for i in 0..ask(COUNT, 0, 0).unwrap_or(0).min(200) {
                // left = 1 means "the picture only, not the label".
                let mut r = RECT { left: 1, top: 0, right: 0, bottom: 0 };
                if WriteProcessMemory(process, remote, &r as *const _ as _, size, null_mut()) == 0
                    || ask(RECT_OF, i, remote as isize).unwrap_or(0) == 0
                    || ReadProcessMemory(process, remote, &mut r as *mut _ as _, size, null_mut()) == 0
                {
                    continue;
                }
                let p = Platform { left: r.left + origin.x, right: r.right + origin.x, top: r.top + origin.y };
                // Only icons you can actually see: not the ones behind a window.
                let at = WindowFromPoint(POINT { x: (p.left + p.right) / 2, y: (r.top + r.bottom) / 2 + origin.y });
                if at == list || class_of(at) == PET_CLASS {
                    found.push(p);
                }
            }
            VirtualFreeEx(process, remote, 0, MEM_RELEASE);
        }
        CloseHandle(process);
    }
    found
}

fn class_of(hwnd: HWND) -> String {
    let mut class = [0u16; 32];
    let n = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), 32) }.max(0) as usize;
    String::from_utf16_lossy(&class[..n])
}

/// Puts a finished picture on a layered window at a screen position.
fn show(hwnd: HWND, big: &Canvas, at: POINT, extra: impl FnOnce(HDC, &mut [u32])) {
    unsafe {
        let screen = GetDC(null_mut());
        let mem = CreateCompatibleDC(screen);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = big.w;
        info.bmiHeader.biHeight = -big.h; // negative = first row is the top
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let dib = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if !dib.is_null() {
            let old = SelectObject(mem, dib);
            let px = std::slice::from_raw_parts_mut(bits as *mut u32, big.px.len());
            px.copy_from_slice(&big.px);
            extra(mem, px);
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

// --------------------------------------------------------------------- the bar

struct Bar {
    theme: Theme,
    pet: Roamer,
    platforms: Vec<Platform>,
    pet_frame: u32,
    apps: Vec<App>,
    active: Option<usize>,
    hover: Option<Target>,
    zones: Vec<Zone>,
    status: Status,
    cpu: Cpu,
    tick: u32,
    zoom: i32,
    screen: (i32, i32),
    replace: bool,
    hidden: bool,
    /// Set by the first click on X; cleared a few seconds later.
    quit_asked: Option<u32>,
}

thread_local! {
    static BAR_STATE: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

impl Bar {
    fn width(&self) -> i32 {
        self.screen.0 / self.zoom
    }

    fn step(&mut self, hwnd: HWND) {
        self.tick = self.tick.wrapping_add(1);
        if self.tick % 10 == 1 {
            refresh_apps(&mut self.apps);
            if self.replace {
                // Explorer likes to bring its taskbar back; put it away again.
                for t in taskbars() {
                    unsafe { ShowWindow(t, SW_HIDE) };
                }
            }
        }
        if self.tick % 20 == 1 {
            self.status = status(&mut self.cpu);
        }
        let front = unsafe { GetForegroundWindow() };
        let active = self.apps.iter().position(|a| a.hwnd == front);
        self.active = active;
        self.zones = layout::zones(self.width(), self.apps.len());

        // Get out of the way of full-screen videos and games.
        let full = unsafe {
            let mut r: RECT = std::mem::zeroed();
            let mut class = [0u16; 32];
            let n = GetClassNameW(front, class.as_mut_ptr(), 32).max(0) as usize;
            let class = String::from_utf16_lossy(&class[..n]);
            GetWindowRect(front, &mut r) != 0
                && r.left <= 0 && r.top <= 0 && r.right >= self.screen.0 && r.bottom >= self.screen.1
                && class != "Progman" && class != "WorkerW"
        };
        if full != self.hidden {
            self.hidden = full;
            unsafe {
                let how = if full { SW_HIDE } else { SW_SHOWNOACTIVATE };
                ShowWindow(hwnd, how);
                ShowWindow(FindWindowW(wide(PET_CLASS).as_ptr(), null()), how);
            }
        }
        if !full {
            self.paint(hwnd);
        }
    }

    fn paint(&self, hwnd: HWND) {
        let art = layout::draw(&Frame {
            width: self.width(), theme: self.theme, windows: self.apps.len(),
            active: self.active, hover: self.hover, status: &self.status, tick: self.tick,
            confirm_quit: self.quit_asked.is_some_and(|t| self.tick.wrapping_sub(t) < 60),
        });
        let big = art.scaled(self.zoom);
        let at = POINT { x: 0, y: self.screen.1 - big.h };
        show(hwnd, &big, at, |mem, px| {
            // App icons are drawn by Windows straight onto the enlarged picture.
            for z in &self.zones {
                if let Target::Window(i) = z.target {
                    let s = 16 * self.zoom;
                    let (x, y) = ((z.x + 3) * self.zoom, (z.y + 2) * self.zoom);
                    unsafe { DrawIconEx(mem, x, y, self.apps[i].icon, s, s, 0, null_mut(), DI_NORMAL) };
                    // Old icons without transparency info leave alpha at 0; make them solid.
                    for yy in y..(y + s).min(big.h) {
                        for xx in x..(x + s).min(big.w) {
                            let k = (yy * big.w + xx) as usize;
                            if px[k] >> 24 == 0 {
                                px[k] = over(px[k] | 0xFF00_0000, big.px[k]);
                            }
                        }
                    }
                }
            }
        });
    }

    fn world(&self) -> World<'_> {
        let mut c = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut c) };
        World {
            width: self.screen.0,
            floor: self.screen.1 - BAR * self.zoom,
            tall: art::SPRITE_H * PET_ZOOM,
            platforms: &self.platforms,
            cursor: (c.x, c.y),
            idle_ms: idle_ms(),
        }
    }

    // CLAUDE 28-12-26 :: the character has its own small window and faster timer.
    // Icons hidden behind a window do not count, so it never stands on nothing.
    fn roam(&mut self, hwnd: HWND) {
        self.pet_frame = self.pet_frame.wrapping_add(1);
        if self.pet_frame % 30 == 1 {
            self.platforms = icons();
        }
        let mut pet = std::mem::replace(&mut self.pet, Roamer::new(0, 0, 1));
        pet.tick(&self.world());
        self.pet = pet;
        let mut small = Canvas::new(art::SPRITE_W, art::SPRITE_H);
        art::hero(&mut small, self.theme, self.pet.pose(), 0, 0, self.pet.face_left);
        let big = small.scaled(PET_ZOOM);
        show(hwnd, &big, POINT { x: self.pet.x - big.w / 2, y: self.pet.y - big.h }, |_, _| {});
    }

    fn scare(&mut self) {
        let mut pet = std::mem::replace(&mut self.pet, Roamer::new(0, 0, 1));
        pet.flee(&self.world());
        self.pet = pet;
    }

    fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        let _ = std::fs::write(data_dir().join("theme.txt"), theme.key());
        // If our wallpaper is in use, the desktop changes along with the bar.
        if data_dir().join("wallpaper.before").exists() {
            let _ = wallpaper(&[theme.key().to_string(), "--set".into()]);
        }
    }

    fn click(&mut self, hwnd: HWND, target: Target) {
        match target {
            Target::Start => {
                // Pressing the Windows key opens Start without copying any of it.
                let key = |up| INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_LWIN, wScan: 0, dwFlags: up, time: 0, dwExtraInfo: 0 } },
                };
                let keys = [key(0), key(KEYEVENTF_KEYUP)];
                unsafe { SendInput(2, keys.as_ptr(), size_of::<INPUT>() as i32) };
            }
            Target::Window(i) => {
                if let Some(a) = self.apps.get(i) {
                    unsafe {
                        if GetForegroundWindow() == a.hwnd {
                            ShowWindow(a.hwnd, SW_MINIMIZE);
                        } else {
                            if IsIconic(a.hwnd) != 0 {
                                ShowWindow(a.hwnd, SW_RESTORE);
                            }
                            SetForegroundWindow(a.hwnd);
                        }
                    }
                }
            }
            Target::Theme => self.set_theme(self.theme.next()),
            // One stray click must not close the bar.
            Target::Quit => {
                if self.quit_asked.is_some_and(|t| self.tick.wrapping_sub(t) < 60) {
                    unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
                }
                self.quit_asked = Some(self.tick);
            }
        }
    }
}

// CLAUDE 28-12-26 :: an "app bar" is how a window asks Windows to keep other
// maximised windows from covering it. Only the solid part is reserved, not the
// strip the character walks in.
fn reserve(hwnd: HWND, screen: (i32, i32), height: i32) {
    let mut d = appbar_data(hwnd);
    unsafe {
        SHAppBarMessage(ABM_NEW, &mut d);
        d.uEdge = ABE_BOTTOM;
        d.rc = RECT { left: 0, top: screen.1 - height, right: screen.0, bottom: screen.1 };
        SHAppBarMessage(ABM_QUERYPOS, &mut d);
        d.rc.top = d.rc.bottom - height;
        SHAppBarMessage(ABM_SETPOS, &mut d);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // CLAUDE 28-12-26 :: Windows can call us again while we are already inside
    // a call (SetForegroundWindow does). try_borrow_mut skips instead of panicking.
    let with = |f: &mut dyn FnMut(&mut Bar)| {
        BAR_STATE.with(|s| {
            if let Ok(mut s) = s.try_borrow_mut() {
                if let Some(bar) = s.as_mut() {
                    f(bar);
                }
            }
        })
    };
    if class_of(hwnd) == PET_CLASS {
        match msg {
            WM_TIMER => with(&mut |b| b.roam(hwnd)),
            WM_LBUTTONDOWN => with(&mut |b| b.scare()),
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            _ => return DefWindowProcW(hwnd, msg, w, l),
        }
        return 0;
    }
    match msg {
        WM_TIMER => with(&mut |b| b.step(hwnd)),
        WM_RBUTTONUP => with(&mut |b| {
            if b.hover == Some(Target::Theme) {
                b.set_theme(b.theme.previous());
            }
        }),
        WM_MOUSEMOVE | WM_LBUTTONUP => with(&mut |b| {
            let x = (l & 0xFFFF) as i16 as i32 / b.zoom;
            let y = (l >> 16 & 0xFFFF) as i16 as i32 / b.zoom;
            b.hover = layout::hit(&b.zones, x, y);
            if msg == WM_LBUTTONUP {
                if let Some(t) = b.hover {
                    b.click(hwnd, t);
                }
            } else {
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                TrackMouseEvent(&mut t);
            }
        }),
        0x02A3 /* WM_MOUSELEAVE */ => with(&mut |b| b.hover = None),
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_DESTROY => {
            let mut d = appbar_data(hwnd);
            SHAppBarMessage(ABM_REMOVE, &mut d);
            restore_taskbar();
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, w, l),
    }
    0
}

fn run(replace: bool) -> Result<()> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if !running().is_null() {
            return Err("already running (use --quit first)".into());
        }
        let instance = GetModuleHandleW(null());
        let class = wide(CLASS);
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = instance;
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&wc);
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(ex, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());
        if hwnd.is_null() {
            return Err("could not create the window".into());
        }
        // 2 screen pixels per art pixel, 3 on very dense displays.
        let zoom = if GetDpiForSystem() >= 168 { 3 } else { 2 };
        let screen = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        if replace {
            // Start the guard BEFORE touching the taskbar.
            std::process::Command::new(std::env::current_exe()?).args(["--guard", &std::process::id().to_string()]).spawn()?;
            hide_taskbar();
        }
        reserve(hwnd, screen, BAR * zoom);
        let pet_class = wide(PET_CLASS);
        wc.lpszClassName = pet_class.as_ptr();
        RegisterClassW(&wc);
        let pet_window = CreateWindowExW(ex, pet_class.as_ptr(), pet_class.as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());
        let mut cpu = Cpu::default();
        let bar = Bar {
            theme: load_theme(),
            pet: Roamer::new(screen.0 / 2, screen.1 - BAR * zoom, GetTickCount()),
            platforms: vec![], pet_frame: 0,
            apps: vec![], active: None, hover: None, zones: vec![],
            status: status(&mut cpu), cpu, tick: 0, zoom, screen, replace, hidden: false, quit_asked: None,
        };
        debug_assert_eq!(TOTAL, SKY + BAR);
        BAR_STATE.with(|s| *s.borrow_mut() = Some(bar));
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, 1, 50, None);
        ShowWindow(pet_window, SW_SHOWNOACTIVATE);
        SetTimer(pet_window, 1, 30, None);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ wallpaper

fn current_wallpaper() -> String {
    let mut buf = [0u16; 1024];
    unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, buf.as_mut_ptr() as _, 0) };
    String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(0)])
}

fn set_wallpaper(path: &str) -> Result<()> {
    let w = wide(path);
    let ok = unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, w.as_ptr() as _, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) };
    if ok == 0 { Err("Windows refused the wallpaper".into()) } else { Ok(()) }
}

fn wallpaper(args: &[String]) -> Result<()> {
    let note = data_dir().join("wallpaper.before");
    if args.iter().any(|a| a == "--undo") {
        let old = std::fs::read_to_string(&note).map_err(|_| "nothing to undo")?;
        set_wallpaper(&old)?;
        std::fs::remove_file(note)?;
        return Ok(());
    }
    let theme = args.iter().find_map(|a| Theme::from_key(a)).unwrap_or_else(load_theme);
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    let path = data_dir().join(format!("wallpaper-{}.png", theme.key()));
    crate::save_png(&path, &scene::wallpaper(theme, w, h).scaled(scene::ZOOM))?;
    println!("painted {}", path.display());
    if args.iter().any(|a| a == "--set") {
        // Remember the FIRST wallpaper only, so --undo returns to the real one.
        if !note.exists() {
            std::fs::write(&note, current_wallpaper())?;
        }
        set_wallpaper(&path.to_string_lossy())?;
    }
    Ok(())
}

pub fn command(args: &[String], replace: bool) -> Result<()> {
    match args.first().map(String::as_str) {
        None | Some("--replace") => run(replace),
        Some("--restore") => {
            // Close a running bar first, or it would hide the taskbar again.
            let h = running();
            if !h.is_null() {
                unsafe { SendMessageTimeoutW(h, WM_CLOSE, 0, 0, SMTO_ABORTIFHUNG, 2000, null_mut()) };
            }
            restore_taskbar();
            Ok(())
        }
        Some("--quit") => {
            let h = running();
            if !h.is_null() {
                unsafe { PostMessageW(h, WM_CLOSE, 0, 0) };
            }
            Ok(())
        }
        Some("--guard") => {
            guard(args.get(1).and_then(|p| p.parse().ok()).ok_or("--guard needs a process id")?);
            Ok(())
        }
        Some("wallpaper") => wallpaper(&args[1..]),
        // What the character can see to stand on, for when it ignores an icon.
        Some("icons") => {
            unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
            let found = icons();
            let mut report = format!("visible icons: {}\n", found.len());
            for p in found {
                report += &format!("left {} right {} top {}\n", p.left, p.right, p.top);
            }
            std::fs::write(data_dir().join("icons.txt"), report)?;
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other}").into()),
    }
}
