use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::news::Question;
use crate::stage::{Failure, Frame, Stage};
use pitterpat_core::cursor::Cursor;
use std::cell::RefCell;
use std::ffi::c_void;
use std::io;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows_sys::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::BOOL;

const TRAY: u32 = WM_APP + 1;
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP: &str = "Pitterpat";

#[derive(Default)]
struct Desktop {
    menu: Vec<Item>,
    orders: Vec<Order>,
    icon: Option<HICON>,
    taskbar_created: u32,
}

thread_local! {
    static DESKTOP: RefCell<Desktop> = RefCell::default();
}

pub struct Windows {
    window: HWND,
    owner: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    first: HGDIOBJ,
    bits: *mut u32,
    size: (i32, i32),
    timer: HANDLE,
    shown: bool,
    busy: bool,
    frames: u32,
    held: bool,
    pressed: bool,
    sound: Vec<u8>,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn failed(what: &str) -> Failure {
    format!("{what}: {}", io::Error::last_os_error()).into()
}

pub fn prepare_console() {
    if std::env::args().len() > 1 {
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
}

pub fn open() -> Result<Box<dyn Stage>, Failure> {
    Ok(Box::new(Windows::open()?))
}

fn make_icon(pixels: &[u32], side: usize, hot: Option<(usize, usize)>) -> Option<HICON> {
    let (colour, bits) = picture((side as i32, side as i32)).ok()?;
    unsafe {
        let target = std::slice::from_raw_parts_mut(bits, side * side);
        for (to, from) in target.iter_mut().zip(pixels) {
            *to = bgra(straight(*from));
        }
        let blank = vec![0u8; side * side.div_ceil(16) * 2];
        let mask = CreateBitmap(side as i32, side as i32, 1, 1, blank.as_ptr().cast());
        let (x, y) = hot.unwrap_or_default();
        let parts = ICONINFO {
            fIcon: i32::from(hot.is_none()),
            xHotspot: x as u32,
            yHotspot: y as u32,
            hbmMask: mask,
            hbmColor: colour,
        };
        let made = CreateIconIndirect(&parts);
        DeleteObject(mask);
        DeleteObject(colour);
        (!made.is_null()).then_some(made)
    }
}

pub fn set_cursor(cursor: Cursor) -> std::io::Result<()> {
    let side = unsafe { GetSystemMetrics(SM_CXCURSOR) }.clamp(24, 256) as usize;
    let art = cursor.art(side);
    let made = make_icon(&art.pixels, side, Some(art.hot)).ok_or_else(std::io::Error::last_os_error)?;
    if unsafe { SetSystemCursor(made, OCR_NORMAL) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn reset_cursor() -> std::io::Result<()> {
    if unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

pub fn ask(question: &Question) -> Option<bool> {
    let style = MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND | MB_TOPMOST;
    match unsafe { MessageBoxW(null_mut(), wide(&question.text).as_ptr(), wide(APP).as_ptr(), style) } {
        IDYES => Some(true),
        IDNO => Some(false),
        _ => None,
    }
}

pub fn browse(page: &str) -> io::Result<()> {
    let (open, page) = (wide("open"), wide(page));
    let done =
        unsafe { ShellExecuteW(null_mut(), open.as_ptr(), page.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    if done as isize > 32 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

pub fn random(secret: &mut [u8]) -> io::Result<()> {
    let flags = BCRYPT_USE_SYSTEM_PREFERRED_RNG;
    match unsafe { BCryptGenRandom(null_mut(), secret.as_mut_ptr(), secret.len() as u32, flags) } {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code)),
    }
}

pub fn autostart_enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(APP).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        ) == ERROR_SUCCESS
    }
}

pub fn set_autostart(on: bool) -> io::Result<()> {
    let (key, name) = (wide(RUN_KEY), wide(APP));
    let code = if on {
        let line = wide(&format!("\"{}\"", std::env::current_exe()?.display()));
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                line.as_ptr().cast(),
                (line.len() * 2) as u32,
            )
        }
    } else {
        match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr()) } {
            ERROR_FILE_NOT_FOUND => ERROR_SUCCESS,
            code => code,
        }
    };
    if code == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(code as i32)) }
}

impl Windows {
    fn open() -> Result<Windows, Failure> {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let module = GetModuleHandleW(null());
            let class = wide(APP);
            let mut kind: WNDCLASSW = zeroed();
            kind.lpfnWndProc = Some(hear);
            kind.hInstance = module;
            kind.lpszClassName = class.as_ptr();
            if RegisterClassW(&kind) == 0 {
                return Err(failed("could not register the window"));
            }
            let make = |style: u32| {
                CreateWindowExW(
                    style,
                    class.as_ptr(),
                    class.as_ptr(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    null_mut(),
                    null_mut(),
                    module,
                    null(),
                )
            };
            let window =
                make(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE);
            let owner = make(WS_EX_TOOLWINDOW);
            if window.is_null() || owner.is_null() {
                return Err(failed("could not open the window"));
            }
            DESKTOP.with_borrow_mut(|d| {
                d.taskbar_created = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
            });
            let mut timer = CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            );
            if timer.is_null() {
                timer = CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS);
            }
            Ok(Windows {
                window,
                owner,
                dc: CreateCompatibleDC(null_mut()),
                bitmap: null_mut(),
                first: null_mut(),
                bits: null_mut(),
                size: (0, 0),
                timer,
                shown: false,
                busy: false,
                frames: 0,
                held: false,
                pressed: false,
                sound: Vec::new(),
            })
        }
    }

    fn resize(&mut self, size: (i32, i32)) -> Result<(), Failure> {
        if self.size == size {
            return Ok(());
        }
        let (bitmap, bits) = picture(size)?;
        unsafe {
            let old = SelectObject(self.dc, bitmap);
            if self.bitmap.is_null() {
                self.first = old;
            } else {
                DeleteObject(self.bitmap);
            }
        }
        self.bitmap = bitmap;
        self.bits = bits;
        self.size = size;
        Ok(())
    }

    fn pump(&self) {
        unsafe {
            let mut m: MSG = zeroed();
            while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &notice(self.owner));
            PlaySoundW(null(), null_mut(), 0);
            DestroyWindow(self.window);
            DestroyWindow(self.owner);
            if !self.bitmap.is_null() {
                SelectObject(self.dc, self.first);
                DeleteObject(self.bitmap);
            }
            DeleteDC(self.dc);
        }
    }
}

fn picture((w, h): (i32, i32)) -> Result<(HBITMAP, *mut u32), Failure> {
    unsafe {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            return Err(failed("could not make a picture"));
        }
        Ok((bitmap, bits.cast()))
    }
}

fn bgra(p: u32) -> u32 {
    (p & 0xFF00_FF00) | ((p & 0xFF) << 16) | ((p >> 16) & 0xFF)
}

fn straight(p: u32) -> u32 {
    let a = p >> 24;
    if a == 0 {
        return 0;
    }
    let part = |shift: u32| ((((p >> shift) & 255) * 255 / a).min(255)) << shift;
    part(0) | part(8) | part(16) | (a << 24)
}

fn notice(owner: HWND) -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = unsafe { zeroed() };
    n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = owner;
    n.uID = 1;
    n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    n.uCallbackMessage = TRAY;
    for (to, from) in n.szTip.iter_mut().zip(wide(APP)) {
        *to = from;
    }
    n
}

fn put_icon(owner: HWND) {
    let Some(icon) = DESKTOP.with_borrow(|d| d.icon) else {
        return;
    };
    let mut n = notice(owner);
    n.hIcon = icon;
    unsafe {
        if Shell_NotifyIconW(NIM_MODIFY, &n) == 0 {
            Shell_NotifyIconW(NIM_ADD, &n);
        }
    }
}

fn fill(menu: HMENU, items: &[Item], orders: &mut Vec<Order>) {
    for item in items {
        unsafe {
            match item {
                Item::Line => {
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                }
                Item::Group(name, inside) => {
                    let sub = CreatePopupMenu();
                    fill(sub, inside, orders);
                    AppendMenuW(menu, MF_POPUP, sub as usize, wide(name).as_ptr());
                }
                Item::Pick(name, on, order) | Item::Tick(name, on, order) => {
                    orders.push(*order);
                    let mark = if *on { MF_CHECKED } else { MF_UNCHECKED };
                    AppendMenuW(menu, MF_STRING | mark, orders.len(), wide(name).as_ptr());
                }
                Item::Act(name, order) => {
                    orders.push(*order);
                    AppendMenuW(menu, MF_STRING, orders.len(), wide(name).as_ptr());
                }
            }
        }
    }
}

fn open_menu(owner: HWND) {
    let items = DESKTOP.with_borrow(|d| d.menu.clone());
    let mut orders = Vec::new();
    unsafe {
        let menu = CreatePopupMenu();
        fill(menu, &items, &mut orders);
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(owner);
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, at.x, at.y, 0, owner, null());
        PostMessageW(owner, WM_NULL, 0, 0);
        DestroyMenu(menu);
        if let Some(order) = (picked as usize).checked_sub(1).and_then(|i| orders.get(i)) {
            DESKTOP.with_borrow_mut(|d| d.orders.push(*order));
        }
    }
}

unsafe extern "system" fn hear(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let taskbar = DESKTOP.with(|d| d.try_borrow().map_or(0, |d| d.taskbar_created));
    match message {
        TRAY => {
            if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) {
                open_menu(window);
            }
            0
        }
        WM_CLOSE | WM_ENDSESSION if message == WM_CLOSE || w != 0 => {
            DESKTOP.with_borrow_mut(|d| d.orders.push(Order::Quit));
            0
        }
        m if m == taskbar && m != 0 => {
            put_icon(window);
            0
        }
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

unsafe extern "system" fn collect(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
    unsafe {
        let screens = &mut *(list as *mut Vec<Screen>);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) != 0 {
            let (mut dx, mut dy) = (96, 96);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let r = info.rcMonitor;
            let screen = Screen {
                x: r.left.into(),
                y: r.top.into(),
                w: (r.right - r.left).into(),
                h: (r.bottom - r.top).into(),
                scale: f64::from(dx) / 96.0,
                density: 1.0,
                covered: false,
            };
            let first = if info.dwFlags & MONITORINFOF_PRIMARY != 0 { 0 } else { screens.len() };
            screens.insert(first, screen);
        }
        1
    }
}

fn rectangle(r: &RECT) -> Screen {
    Screen {
        x: r.left.into(),
        y: r.top.into(),
        w: (r.right - r.left).into(),
        h: (r.bottom - r.top).into(),
        scale: 1.0,
        density: 1.0,
        covered: false,
    }
}

fn fills(window: &Screen, screen: &Screen) -> bool {
    window.x <= screen.x
        && window.y <= screen.y
        && window.x + window.w >= screen.x + screen.w
        && window.y + window.h >= screen.y + screen.h
}

struct Fronts<'a> {
    screens: &'a mut Vec<Screen>,
    settled: Vec<bool>,
}

unsafe extern "system" fn inspect(window: HWND, fronts: LPARAM) -> BOOL {
    unsafe {
        let fronts = &mut *(fronts as *mut Fronts);
        let extra = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let passive = extra & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) != 0;
        if passive || IsWindowVisible(window) == 0 || IsIconic(window) != 0 {
            return 1;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
        let mut r: RECT = zeroed();
        if cloaked != 0 || GetWindowRect(window, &mut r) == 0 {
            return 1;
        }
        let mut name = [0u16; 32];
        let letters = GetClassNameW(window, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
        let name = String::from_utf16_lossy(&name[..letters]);
        let desktop = name == "Progman" || name == "WorkerW";
        let framed = GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION;
        let area = rectangle(&r);
        for (screen, settled) in fronts.screens.iter_mut().zip(&mut fronts.settled) {
            let (x, y) = screen.middle();
            if !*settled && area.contains(x, y) {
                *settled = true;
                screen.covered = !desktop && !framed && fills(&area, screen);
            }
        }
        fronts.settled.iter().any(|s| !s).into()
    }
}

impl Stage for Windows {
    fn desk(&mut self) -> Desk {
        let mut screens: Vec<Screen> = Vec::new();
        unsafe {
            EnumDisplayMonitors(null_mut(), null(), Some(collect), &raw mut screens as LPARAM);
            let mut fronts = Fronts { settled: vec![false; screens.len()], screens: &mut screens };
            EnumWindows(Some(inspect), &raw mut fronts as LPARAM);
            let mut state = 0;
            self.busy =
                SHQueryUserNotificationState(&mut state) == S_OK && state == QUNS_RUNNING_D3D_FULL_SCREEN;
        }
        if self.busy {
            self.hide();
        }
        Desk::new(screens)
    }

    fn pointer(&mut self) -> Option<(f64, f64)> {
        unsafe {
            let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
            let state = GetAsyncKeyState(button.into()) as u16;
            let down = state & 0x8000 != 0;
            self.pressed |= (down || state & 1 != 0) && !self.held;
            self.held = down;
            let mut at = POINT { x: 0, y: 0 };
            (GetCursorPos(&mut at) != 0).then(|| (at.x.into(), at.y.into()))
        }
    }

    fn clicked(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
    }

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        if self.busy {
            return Ok(());
        }
        let size = (f.canvas.width as i32, f.canvas.height as i32);
        self.resize(size)?;
        unsafe {
            let target = std::slice::from_raw_parts_mut(self.bits, f.canvas.pixels.len());
            for (to, from) in target.iter_mut().zip(&f.canvas.pixels) {
                *to = bgra(*from);
            }
            let at = POINT { x: f.left, y: f.top };
            let area = SIZE { cx: size.0, cy: size.1 };
            let from = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(self.window, null_mut(), &at, &area, self.dc, &from, 0, &blend, ULW_ALPHA);
            if !self.shown {
                ShowWindow(self.window, SW_SHOWNOACTIVATE);
                self.shown = true;
            }
            if self.frames.is_multiple_of(60) {
                let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                SetWindowPos(self.window, HWND_TOPMOST, 0, 0, 0, 0, keep);
            }
        }
        self.frames = self.frames.wrapping_add(1);
        Ok(())
    }

    fn hide(&mut self) {
        unsafe { ShowWindow(self.window, SW_HIDE) };
        self.shown = false;
    }

    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize) {
        let made = make_icon(&icon, side, None);
        let old = DESKTOP.with_borrow_mut(|d| {
            d.menu = items;
            std::mem::replace(&mut d.icon, made)
        });
        put_icon(self.owner);
        if let Some(old) = old {
            unsafe { DestroyIcon(old) };
        }
    }

    fn orders(&mut self) -> Vec<Order> {
        DESKTOP.with_borrow_mut(|d| std::mem::take(&mut d.orders))
    }

    fn wait(&mut self, time: Duration) -> Result<(), Failure> {
        let end = Instant::now() + time;
        self.pump();
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() || DESKTOP.with_borrow(|d| !d.orders.is_empty()) {
                return Ok(());
            }
            unsafe {
                let due = -((left.as_nanos() / 100).max(1) as i64);
                let armed =
                    !self.timer.is_null() && SetWaitableTimer(self.timer, &due, 0, None, null(), 0) != 0;
                let (count, spare) = if armed { (1, INFINITE) } else { (0, left.as_millis().max(1) as u32) };
                MsgWaitForMultipleObjectsEx(count, &self.timer, spare, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
            self.pump();
        }
    }

    fn sound(&mut self, wav: Vec<u8>) {
        unsafe {
            PlaySoundW(null(), null_mut(), 0);
            self.sound = wav;
            PlaySoundW(self.sound.as_ptr().cast(), null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_swap_red_and_blue_and_keep_alpha() {
        assert_eq!(bgra(0x80_11_22_33), 0x80_33_22_11);
    }

    #[test]
    fn a_window_must_reach_every_edge_to_fill_a_screen() {
        let area = |left, top, right, bottom| rectangle(&RECT { left, top, right, bottom });
        let screen = area(1920, 0, 3840, 1080);
        assert!(fills(&area(1920, 0, 3840, 1080), &screen));
        assert!(!fills(&area(1920, 0, 3840, 1032), &screen));
        assert!(!fills(&area(0, 0, 1920, 1080), &screen));
    }

    #[test]
    fn icons_lose_their_premultiplication() {
        assert_eq!(straight(0x80_40_20_00), 0x80_7F_3F_00);
        assert_eq!(straight(0), 0);
    }
}
