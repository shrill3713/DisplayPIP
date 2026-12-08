//! DisplayPIP mirrors a Windows display using Windows Graphics Capture and Direct3D 11.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod locale;

use locale::{Language, Strings};
use std::cell::RefCell;
use std::io;
use std::mem::size_of;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows::{
    core::*,
    Foundation::TypedEventHandler,
    Graphics::{
        Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession},
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
    },
    Win32::{
        Devices::Display::*,
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, *},
            Gdi::*,
        },
        System::{
            LibraryLoader::GetModuleHandleW,
            WinRT::{
                Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
                Graphics::Capture::IGraphicsCaptureItemInterop,
                RoInitialize, RO_INIT_MULTITHREADED,
            },
        },
        UI::{
            HiDpi::*,
            Input::KeyboardAndMouse::{VK_ESCAPE, VK_F11},
            WindowsAndMessaging::*,
        },
    },
};

const PIXEL_FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;
const PRESENT_INTERVAL: Duration = Duration::from_nanos(33_333_334);
const WM_PRESENT_STATUS: u32 = WM_APP + 1;
static NEXT_CAPTURE_ID: AtomicUsize = AtomicUsize::new(1);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn set_text(h: HWND, s: &str) {
    let t = wide(s);
    let _ = SetWindowTextW(h, PCWSTR(t.as_ptr()));
}

struct SendDev(IDirect3DDevice);
unsafe impl Send for SendDev {}
impl SendDev {
    fn get(&self) -> &IDirect3DDevice {
        &self.0
    }
}

#[derive(Clone)]
struct Mon {
    h: HMONITOR,
    rect: RECT,
    work_area: RECT,
    primary: bool,
    gdi: String,  // e.g. \\.\DISPLAY3
    name: String, // monitor name from its EDID
    device_path: String,
}

impl Mon {
    fn source_id(&self) -> &str {
        if self.device_path.is_empty() { &self.gdi } else { &self.device_path }
    }

    fn matches_source(&self, source: Option<&str>) -> bool {
        source.is_some_and(|id| self.source_id().eq_ignore_ascii_case(id))
    }
}

fn utf16_to_string(a: &[u16]) -> String {
    let n = a.iter().position(|&c| c == 0).unwrap_or(a.len());
    String::from_utf16_lossy(&a[..n])
}

/// Returns the GDI name, friendly name and device path for each active output.
fn display_names() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    unsafe {
        let (mut np, mut nm) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) != ERROR_SUCCESS {
            return out;
        }
        let mut paths: Vec<DISPLAYCONFIG_PATH_INFO> =
            (0..np).map(|_| std::mem::zeroed()).collect();
        let mut modes: Vec<DISPLAYCONFIG_MODE_INFO> =
            (0..nm).map(|_| std::mem::zeroed()).collect();
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut np,
            paths.as_mut_ptr(),
            &mut nm,
            modes.as_mut_ptr(),
            None,
        ) != ERROR_SUCCESS
        {
            return out;
        }
        for p in paths.iter().take(np as usize) {
            let mut sn: DISPLAYCONFIG_SOURCE_DEVICE_NAME = std::mem::zeroed();
            sn.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            sn.header.size = size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            sn.header.adapterId = p.sourceInfo.adapterId;
            sn.header.id = p.sourceInfo.id;
            if DisplayConfigGetDeviceInfo(&mut sn.header) != 0 {
                continue;
            }

            let mut tn: DISPLAYCONFIG_TARGET_DEVICE_NAME = std::mem::zeroed();
            tn.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            tn.header.size = size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
            tn.header.adapterId = p.targetInfo.adapterId;
            tn.header.id = p.targetInfo.id;
            if DisplayConfigGetDeviceInfo(&mut tn.header) != 0 {
                continue;
            }

            out.push((
                utf16_to_string(&sn.viewGdiDeviceName),
                utf16_to_string(&tn.monitorFriendlyDeviceName),
                utf16_to_string(&tn.monitorDevicePath),
            ));
        }
    }
    out
}

unsafe extern "system" fn enum_cb(h: HMONITOR, _: HDC, _: *mut RECT, lp: LPARAM) -> BOOL {
    let v = &mut *(lp.0 as *mut Vec<Mon>);
    let mut mi: MONITORINFOEXW = std::mem::zeroed();
    mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(h, &mut mi as *mut MONITORINFOEXW as *mut MONITORINFO).as_bool() {
        v.push(Mon {
            h,
            rect: mi.monitorInfo.rcMonitor,
            work_area: mi.monitorInfo.rcWork,
            primary: mi.monitorInfo.dwFlags & 1 != 0,
            gdi: utf16_to_string(&mi.szDevice),
            name: String::new(),
            device_path: String::new(),
        });
    }
    BOOL(1)
}

fn monitors() -> Vec<Mon> {
    let mut v: Vec<Mon> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(enum_cb), LPARAM(&mut v as *mut _ as isize));
    }
    let names = display_names();
    for m in v.iter_mut() {
        if let Some((_, n, path)) = names.iter().find(|(g, _, _)| *g == m.gdi) {
            m.name = n.clone();
            m.device_path = path.clone();
        }
    }
    v
}

/// Display label: "LG TV SSCR2 - 1920x1080 [primary]".
fn mon_label(m: &Mon, strings: &Strings) -> String {
    let name = if m.name.trim().is_empty() { strings.unnamed_monitor } else { &m.name };
    let primary = if m.primary { format!(" [{}]", strings.primary) } else { String::new() };
    format!(
        "{} - {}x{}{}",
        name,
        m.rect.right - m.rect.left,
        m.rect.bottom - m.rect.top,
        primary,
    )
}

struct Capture {
    id: usize,
    window: HWND,
    source_bounds: RECT,
    feed: Option<CaptureFeed>,
    // Keep the presented frame on the GPU when the live feed is closed.
    _swap_chain: IDXGISwapChain1,
}

struct CaptureFeed {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    token: windows::Foundation::EventRegistrationToken,
}

impl Drop for CaptureFeed {
    fn drop(&mut self) {
        let _ = self.pool.RemoveFrameArrived(self.token);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

impl Capture {
    unsafe fn start(parent: HWND, source: &Mon, rect: RECT) -> Result<Self> {
        let id = NEXT_CAPTURE_ID.fetch_add(1, Ordering::Relaxed);
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("DisplayPIPVideo"),
            w!(""),
            WS_CHILD | WS_VISIBLE,
            rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top,
            parent,
            None,
            instance,
            None,
        )?;
        match Self::start_inner(source, window, parent, id) {
            Ok((feed, swap_chain)) => Ok(Self {
                id,
                window,
                source_bounds: source.rect,
                feed: Some(feed),
                _swap_chain: swap_chain,
            }),
            Err(error) => {
                let _ = DestroyWindow(window);
                Err(error)
            }
        }
    }

    fn start_inner(
        src: &Mon,
        hwnd: HWND,
        parent: HWND,
        id: usize,
    ) -> Result<(CaptureFeed, IDXGISwapChain1)> {
        // D3D11 device
        let mut device: Option<ID3D11Device> = None;
        let mut ctx: Option<ID3D11DeviceContext> = None;
        unsafe {
            D3D11CreateDevice(
                None::<&IDXGIAdapter>,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )?;
        }
        let device = device.unwrap();
        let ctx = ctx.unwrap();
        let mt: ID3D11Multithread = ctx.cast()?;
        unsafe {
            let _ = mt.SetMultithreadProtected(true);
        }
        let dxgi_dev: IDXGIDevice = device.cast()?;
        let winrt_dev: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi_dev)?.cast()? };

        // Capture the source monitor
        let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForMonitor(src.h)? };
        let size = item.Size()?;

        // Swap chain (STRETCH: DWM scales it to the window)
        let factory2: IDXGIFactory2 = unsafe { dxgi_dev.GetAdapter()?.GetParent()? };
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.Width as u32,
            Height: size.Height as u32,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            Stereo: FALSE,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            Flags: 0,
        };
        let swap: IDXGISwapChain1 =
            unsafe { factory2.CreateSwapChainForHwnd(&device, hwnd, &desc, None, None)? };
        unsafe {
            let _ = factory2.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER);
        }

        // Frame pool + handler
        let pool =
            Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt_dev, PIXEL_FORMAT, 2, size)?;
        let session = pool.CreateCaptureSession(&item)?;

        let pool_h = pool.clone();
        let dev_h = SendDev(winrt_dev.clone());
        let swap_h = swap.clone();
        let ctx_h = ctx.clone();
        let mut pool_size = (size.Width as u32, size.Height as u32);
        let mut swap_size = pool_size;
        let mut last_present_attempt: Option<Instant> = None;
        let mut last_error: Option<HRESULT> = None;
        let parent_handle = parent.0 as usize;

        let token = pool.FrameArrived(&TypedEventHandler::<
            Direct3D11CaptureFramePool,
            IInspectable,
        >::new(move |_, _| {
            let frame = match pool_h.TryGetNextFrame() {
                Ok(f) => f,
                Err(_) => return Ok(()),
            };
            // Consume incoming frames even when skipping them so the pool stays fresh.
            let now = Instant::now();
            if last_present_attempt.is_some_and(|last| now.duration_since(last) < PRESENT_INTERVAL) {
                return Ok(());
            }
            last_present_attempt = Some(now);

            let present = (|| -> Result<bool> {
                let size = frame.ContentSize()?;
                if size.Width <= 0 || size.Height <= 0 {
                    return Ok(false);
                }
                let dimensions = (size.Width as u32, size.Height as u32);
                if dimensions != pool_size {
                    drop(frame);
                    pool_h.Recreate(dev_h.get(), PIXEL_FORMAT, 2, size)?;
                    pool_size = dimensions;
                    return Ok(false);
                }
                if swap_size != pool_size {
                    unsafe {
                        swap_h.ResizeBuffers(
                            0,
                            pool_size.0,
                            pool_size.1,
                            DXGI_FORMAT_UNKNOWN,
                            DXGI_SWAP_CHAIN_FLAG(0),
                        )?;
                    }
                    swap_size = pool_size;
                }
                let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
                let tex: ID3D11Texture2D = unsafe { access.GetInterface()? };
                let back: ID3D11Texture2D = unsafe { swap_h.GetBuffer(0)? };
                unsafe {
                    ctx_h.CopyResource(&back, &tex);
                }
                drop(back);
                last_present_attempt = Some(Instant::now());
                unsafe { swap_h.Present(0, DXGI_PRESENT(0)).ok()? };
                Ok(true)
            })();
            let error = match present {
                Ok(true) => None,
                Ok(false) => return Ok(()),
                Err(error) => Some(error.code()),
            };
            if error != last_error {
                let code = error.map_or(0, |error| error.0 as isize);
                let preview = HWND(parent_handle as *mut _);
                if unsafe { PostMessageW(preview, WM_PRESENT_STATUS, WPARAM(id), LPARAM(code)) }.is_ok() {
                    last_error = error;
                }
            }
            Ok(())
        }))?;

        let _ = session.SetIsCursorCaptureEnabled(true);
        // Windows 11 only; ignored on Windows 10 (yellow border).
        let _ = session.SetIsBorderRequired(false);
        let feed = CaptureFeed { pool, session, token };
        feed.session.StartCapture()?;
        Ok((feed, swap))
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        drop(self.feed.take());
        unsafe {
            if IsWindow(self.window).as_bool() {
                let _ = DestroyWindow(self.window);
            }
        }
    }
}

const ID_ALWAYS_ON_TOP: usize = 1;
const ID_SCALING: usize = 2;
const ID_PLAY_PAUSE: usize = 3;
const ID_MAXIMIZE_RESTORE: usize = 4;
const ID_FULL_SCREEN: usize = 5;
const ID_FRAMELESS: usize = 6;
const ID_MINIMIZE: usize = 7;
const ID_CLOSE: usize = 8;
const ID_FIRST_LANGUAGE: usize = 10;
const ID_FIRST_DISPLAY: usize = 100;

struct Settings {
    bounds: Option<RECT>,
    source: Option<String>,
    always_on_top: bool,
    stretch: bool,
    language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            bounds: None, source: None, always_on_top: true, stretch: false,
            language: Language::default(),
        }
    }
}

impl Settings {
    fn path() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("DisplayPIP").join("settings.ini"))
    }

    fn load() -> Self {
        let Some(path) = Self::path() else { return Self::default() };
        let Ok(contents) = std::fs::read_to_string(path) else { return Self::default() };
        let mut settings = Self::default();
        for (key, value) in contents.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "source" if !value.is_empty() => settings.source = Some(value.to_owned()),
                "always_on_top" => settings.always_on_top = value != "off",
                "scale" => settings.stretch = value == "stretch",
                "language" => settings.language = Language::from_code(value),
                "window" => {
                    let mut values = value.split(',').map(str::parse::<i32>);
                    if let (Some(Ok(left)), Some(Ok(top)), Some(Ok(right)), Some(Ok(bottom)), None) =
                        (values.next(), values.next(), values.next(), values.next(), values.next())
                    {
                        let bounds = RECT { left, top, right, bottom };
                        settings.bounds = window_size(bounds).map(|_| bounds);
                    }
                }
                _ => {}
            }
        }
        settings
    }

    fn save(&self) -> io::Result<()> {
        let Some(path) = Self::path() else { return Ok(()) };
        let folder = path.parent().unwrap();
        std::fs::create_dir_all(folder)?;
        let source = self.source.as_deref().unwrap_or_default();
        let top = if self.always_on_top { "on" } else { "off" };
        let scale = if self.stretch { "stretch" } else { "fit" };
        let language = self.language.code();
        let mut contents = format!("source={source}\nalways_on_top={top}\nscale={scale}\nlanguage={language}\n");
        if let Some(rect) = self.bounds {
            contents.push_str(&format!("window={},{},{},{}\n", rect.left, rect.top, rect.right, rect.bottom));
        }
        let temp = folder.join(format!("settings-{}.tmp", std::process::id()));
        std::fs::write(&temp, contents)?;
        if let Err(error) = std::fs::rename(&temp, path) {
            let _ = std::fs::remove_file(&temp);
            return Err(error);
        }
        Ok(())
    }
}

struct Preview {
    displays: Vec<Mon>,
    capture: Option<Capture>,
    settings: Settings,
    check_placement_on_restore: bool,
    paused: bool,
    full_screen: Option<FullScreen>,
    changing_window_mode: bool,
    status: PreviewStatus,
    frameless: bool,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum PreviewStatus {
    Live,
    Paused,
    Disconnected,
    ConnectDisplay,
    SelectDisplay,
    MovePreview,
    CaptureFailed(u32),
    FrameError(u32),
}

impl PreviewStatus {
    fn title(self, strings: &Strings) -> String {
        let message = match self {
            Self::Live => return "DisplayPIP".to_owned(),
            Self::Paused => strings.paused,
            Self::Disconnected => strings.disconnected,
            Self::ConnectDisplay => strings.connect_display,
            Self::SelectDisplay => strings.select_display,
            Self::MovePreview => strings.move_preview,
            Self::CaptureFailed(code) => return format!("DisplayPIP | {} (0x{code:08X})", strings.capture_failed),
            Self::FrameError(code) => return format!("DisplayPIP | {} (0x{code:08X})", strings.frame_error),
        };
        format!("DisplayPIP | {message}")
    }
}

struct FullScreen {
    placement: WINDOWPLACEMENT,
    window_style: isize,
    menu: HMENU,
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
}

unsafe fn set_status(window: HWND, status: PreviewStatus) {
    let changed = PREVIEW.with(|preview| {
        let mut preview = preview.borrow_mut();
        let preview = preview.as_mut().unwrap();
        if preview.status == status {
            return false;
        }
        preview.status = status;
        true
    });
    if changed {
        refresh_status_title(window);
    }
}

unsafe fn refresh_status_title(window: HWND) {
    let title = PREVIEW.with(|preview| {
        let preview = preview.borrow();
        let preview = preview.as_ref().unwrap();
        preview.status.title(preview.settings.language.strings())
    });
    set_text(window, &title);
}

unsafe fn append_menu(menu: HMENU, flags: MENU_ITEM_FLAGS, id: usize, label: &str) -> Result<()> {
    let label = wide(label);
    AppendMenuW(menu, flags, id, PCWSTR(label.as_ptr()))
}

unsafe fn append_submenu(menu: HMENU, label: &str) -> Result<HMENU> {
    let submenu = CreatePopupMenu()?;
    if let Err(error) = append_menu(menu, MF_POPUP, submenu.0 as usize, label) {
        let _ = DestroyMenu(submenu);
        return Err(error);
    }
    Ok(submenu)
}

unsafe fn build_menu(context: bool) -> Result<HMENU> {
    let (displays, source, always_on_top, stretch, paused, language, frameless, status) = PREVIEW.with(|preview| {
        let preview = preview.borrow();
        let preview = preview.as_ref().unwrap();
        (preview.displays.clone(), preview.settings.source.clone(),
            preview.settings.always_on_top, preview.settings.stretch, preview.paused,
            preview.settings.language, preview.frameless, preview.status)
    });
    let strings = language.strings();
    let menu = if context { CreatePopupMenu()? } else { CreateMenu()? };
    let result = (|| -> Result<()> {
        if context && status != PreviewStatus::Live {
            append_menu(menu, MF_STRING | MF_GRAYED, 0, &status.title(strings))?;
            append_menu(menu, MF_SEPARATOR, 0, "")?;
        }
        let display_menu = append_submenu(menu, strings.display)?;
        for (index, display) in displays.iter().enumerate() {
            let label = mon_label(display, strings).replace('&', "&&");
            let mut flags = MF_STRING;
            if display.matches_source(source.as_deref()) {
                flags |= MF_CHECKED;
            }
            append_menu(display_menu, flags, ID_FIRST_DISPLAY + index, &label)?;
        }
        let view = append_submenu(menu, strings.view)?;
        append_menu(view, MF_STRING, ID_MAXIMIZE_RESTORE, strings.maximize_restore)?;
        append_menu(view, MF_STRING, ID_FULL_SCREEN, &format!("{}\tF11", strings.full_screen))?;
        if !context {
            let frame = if frameless { strings.show_frame } else { strings.frameless };
            append_menu(view, MF_STRING, ID_FRAMELESS, frame)?;
        }
        let top = if always_on_top { strings.top_on } else { strings.top_off };
        append_menu(view, MF_STRING, ID_ALWAYS_ON_TOP, top)?;
        let scaling = if stretch { strings.stretch } else { strings.fit };
        append_menu(view, MF_STRING, ID_SCALING, scaling)?;
        let playback = if paused { strings.play } else { strings.pause };
        append_menu(menu, MF_STRING, ID_PLAY_PAUSE, playback)?;
        let language_menu = append_submenu(menu, strings.language)?;
        for (index, option) in Language::ALL.into_iter().enumerate() {
            let flags = if language == option { MF_STRING | MF_CHECKED } else { MF_STRING };
            append_menu(language_menu, flags, ID_FIRST_LANGUAGE + index, option.name())?;
        }
        if context {
            append_menu(menu, MF_SEPARATOR, 0, "")?;
            append_menu(menu, MF_STRING, ID_FRAMELESS, strings.show_frame)?;
            append_menu(menu, MF_STRING, ID_MINIMIZE, strings.minimize)?;
            append_menu(menu, MF_STRING, ID_CLOSE, strings.close)?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = DestroyMenu(menu);
    }
    result.map(|_| menu)
}

unsafe fn refresh_menu(window: HWND) -> Result<()> {
    let menu = build_menu(false)?;
    if let Err(error) = SetMenu(window, menu) {
        let _ = DestroyMenu(menu);
        return Err(error);
    }
    Ok(())
}

unsafe fn replace_menu(window: HWND) {
    if is_full_screen() || is_frameless_windowed() {
        return;
    }
    let old_menu = GetMenu(window);
    if refresh_menu(window).is_ok() && !old_menu.0.is_null() {
        let _ = DestroyMenu(old_menu);
    }
}

fn is_full_screen() -> bool {
    PREVIEW.with(|preview| preview.borrow().as_ref().is_some_and(|preview| preview.full_screen.is_some()))
}

fn is_frameless_windowed() -> bool {
    PREVIEW.with(|preview| {
        preview.borrow().as_ref().is_some_and(|preview| preview.frameless && preview.full_screen.is_none())
    })
}

unsafe fn toggle_frameless(window: HWND) -> Result<()> {
    let enabled = !is_frameless_windowed();
    PREVIEW.with(|preview| {
        let mut preview = preview.borrow_mut();
        let preview = preview.as_mut().unwrap();
        preview.changing_window_mode = true;
        preview.frameless = enabled;
    });
    let menu_result = if enabled {
        let old_menu = GetMenu(window);
        let result = SetMenu(window, None);
        if result.is_ok() && !old_menu.0.is_null() {
            let _ = DestroyMenu(old_menu);
        }
        result
    } else {
        refresh_menu(window)
    };
    if menu_result.is_err() {
        PREVIEW.with(|preview| preview.borrow_mut().as_mut().unwrap().frameless = !enabled);
    }
    let frame_result = SetWindowPos(window, None, 0, 0, 0, 0,
        SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    PREVIEW.with(|preview| preview.borrow_mut().as_mut().unwrap().changing_window_mode = false);
    remember_window_bounds(window);
    update_capture(window);
    menu_result.and(frame_result)
}

fn screen_point(lparam: LPARAM) -> POINT {
    POINT { x: lparam.0 as i16 as i32, y: (lparam.0 >> 16) as i16 as i32 }
}

unsafe fn frameless_hit_test(window: HWND, point: POINT) -> LRESULT {
    if IsZoomed(window).as_bool() {
        return LRESULT(HTCAPTION as isize);
    }
    let mut bounds = RECT::default();
    if GetWindowRect(window, &mut bounds).is_err() {
        return LRESULT(HTCAPTION as isize);
    }
    let resize_zone = 8 * GetDpiForWindow(window).max(96) as i32 / 96;
    let horizontal = resize_zone.min((bounds.right - bounds.left) / 3);
    let vertical = resize_zone.min((bounds.bottom - bounds.top) / 3);
    let left = point.x < bounds.left + horizontal;
    let right = point.x >= bounds.right - horizontal;
    let top = point.y < bounds.top + vertical;
    let bottom = point.y >= bounds.bottom - vertical;
    let hit = match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, _, _, _) => HTLEFT,
        (_, true, _, _) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ => HTCAPTION,
    };
    LRESULT(hit as isize)
}

unsafe fn show_context_menu(window: HWND, lparam: LPARAM) -> Result<()> {
    let mut point = screen_point(lparam);
    if lparam.0 == -1 {
        // The keyboard context-menu action does not supply a mouse position.
        let mut bounds = RECT::default();
        GetWindowRect(window, &mut bounds)?;
        point = POINT { x: bounds.left + 8, y: bounds.top + 8 };
    }
    let menu = build_menu(true)?;
    let _ = SetForegroundWindow(window);
    let command = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        point.x, point.y, 0, window, None).0;
    let _ = DestroyMenu(menu);
    let _ = PostMessageW(window, WM_NULL, WPARAM(0), LPARAM(0));
    if command > 0 {
        PostMessageW(window, WM_COMMAND, WPARAM(command as usize), LPARAM(0))?;
    }
    Ok(())
}

unsafe fn full_screen_rect(window: HWND) -> Result<RECT> {
    let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(monitor, &mut info).as_bool() {
        Ok(info.rcMonitor)
    } else {
        Err(Error::from_win32())
    }
}

unsafe fn apply_full_screen_rect(window: HWND, rect: RECT) -> Result<()> {
    SetWindowPos(window, None, rect.left, rect.top, rect.right - rect.left,
        rect.bottom - rect.top, SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOACTIVATE)
}

unsafe fn toggle_full_screen(window: HWND) -> Result<()> {
    if is_full_screen() {
        let saved = PREVIEW.with(|preview| {
            let mut preview = preview.borrow_mut();
            let preview = preview.as_mut().unwrap();
            preview.changing_window_mode = true;
            preview.full_screen.take().unwrap()
        });
        SetWindowLongPtrW(window, GWL_STYLE, saved.window_style);
        let menu_result = SetMenu(window, saved.menu);
        if menu_result.is_err() {
            let _ = DestroyMenu(saved.menu);
        }
        let placement_result = SetWindowPlacement(window, &saved.placement);
        let frame_result = SetWindowPos(window, None, 0, 0, 0, 0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        PREVIEW.with(|preview| preview.borrow_mut().as_mut().unwrap().changing_window_mode = false);
        replace_menu(window);
        remember_window_bounds(window);
        update_capture(window);
        menu_result.and(placement_result).and(frame_result)
    } else {
        let rect = full_screen_rect(window)?;
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        GetWindowPlacement(window, &mut placement)?;
        let saved = FullScreen {
            placement,
            window_style: GetWindowLongPtrW(window, GWL_STYLE) & !((WS_MINIMIZE | WS_MAXIMIZE).0 as isize),
            menu: GetMenu(window),
        };
        PREVIEW.with(|preview| {
            let mut preview = preview.borrow_mut();
            let preview = preview.as_mut().unwrap();
            preview.changing_window_mode = true;
            preview.full_screen = Some(saved);
        });
        if let Err(error) = SetMenu(window, None) {
            PREVIEW.with(|preview| {
                let mut preview = preview.borrow_mut();
                let preview = preview.as_mut().unwrap();
                preview.full_screen = None;
                preview.changing_window_mode = false;
            });
            return Err(error);
        }
        SetWindowLongPtrW(window, GWL_STYLE, (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN).0 as isize);
        if let Err(error) = apply_full_screen_rect(window, rect) {
            // Restore the frame and menu if the full-screen resize fails.
            let _ = toggle_full_screen(window);
            return Err(error);
        }
        PREVIEW.with(|preview| preview.borrow_mut().as_mut().unwrap().changing_window_mode = false);
        update_capture(window);
        Ok(())
    }
}

fn stop_capture() {
    let capture = PREVIEW.with(|preview| {
        preview.borrow_mut().as_mut().and_then(|preview| preview.capture.take())
    });
    drop(capture);
}

fn window_size(rect: RECT) -> Option<(i32, i32)> {
    let width = rect.right.checked_sub(rect.left)?;
    let height = rect.bottom.checked_sub(rect.top)?;
    (width > 0 && height > 0).then_some((width, height))
}

fn window_on_display(rect: RECT, displays: &[Mon]) -> bool {
    let Some((width, height)) = window_size(rect) else { return false };
    displays.iter().any(|display| {
        let work = display.work_area;
        let visible_width = rect.right.min(work.right).saturating_sub(rect.left.max(work.left));
        let visible_title_height = rect.top.saturating_add(32).min(work.bottom)
            .saturating_sub(rect.top.max(work.top));
        // Keep positions where the title bar remains reachable, including snapped windows.
        visible_width >= width.min(100) && visible_title_height >= height.min(16)
    })
}

fn window_placement(saved: Option<RECT>, displays: &[Mon], dpi: i32) -> Option<RECT> {
    if let Some(saved) = saved.filter(|rect| window_on_display(*rect, displays)) {
        return Some(saved);
    }
    let work = displays.iter().find(|display| display.primary)
        .or_else(|| displays.first())?.work_area;
    let (work_width, work_height) = window_size(work)?;
    let (width, height) = saved.and_then(window_size).unwrap_or((360 * dpi / 96, 250 * dpi / 96));
    let width = width.min(work_width);
    let height = height.min(work_height);
    let margin = 12 * dpi / 96;
    let x = work.right - width - margin.min(work_width - width);
    let y = work.bottom - height - margin.min(work_height - height);
    Some(RECT { left: x, top: y, right: x + width, bottom: y + height })
}

unsafe fn remember_window_bounds(window: HWND) {
    if IsIconic(window).as_bool() || IsZoomed(window).as_bool() || !IsWindowVisible(window).as_bool() {
        return;
    }
    let mut bounds = RECT::default();
    if GetWindowRect(window, &mut bounds).is_err() || window_size(bounds).is_none() {
        return;
    }
    let replacement = PREVIEW.with(|preview| {
        let mut preview = preview.borrow_mut();
        let preview = preview.as_mut()?;
        if preview.full_screen.is_some() || preview.changing_window_mode {
            return None;
        }
        let check_placement = std::mem::take(&mut preview.check_placement_on_restore);
        preview.settings.bounds = Some(bounds);
        if check_placement && !window_on_display(bounds, &preview.displays) {
            window_placement(Some(bounds), &preview.displays, GetDpiForSystem().max(96) as i32)
        } else {
            None
        }
    });
    if let Some(rect) = replacement {
        let _ = SetWindowPos(window, None, rect.left, rect.top, rect.right - rect.left,
            rect.bottom - rect.top, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

fn image_rect(client: RECT, source: RECT, stretch: bool) -> RECT {
    let width = i64::from(client.right.max(1));
    let height = i64::from(client.bottom.max(1));
    let source_width = (i64::from(source.right) - i64::from(source.left)).max(1);
    let source_height = (i64::from(source.bottom) - i64::from(source.top)).max(1);
    let (image_width, image_height) = if stretch {
        (width, height)
    } else if width * source_height <= height * source_width {
        (width, (width * source_height / source_width).max(1))
    } else {
        ((height * source_width / source_height).max(1), height)
    };
    let left = (width - image_width) / 2;
    let top = (height - image_height) / 2;
    RECT {
        left: left as i32,
        top: top as i32,
        right: (left + image_width) as i32,
        bottom: (top + image_height) as i32,
    }
}

unsafe fn resize_video(child: HWND, rect: RECT) {
    let _ = SetWindowPos(child, None, rect.left, rect.top, rect.right - rect.left,
        rect.bottom - rect.top, SWP_NOZORDER | SWP_NOACTIVATE);
}

unsafe fn update_capture(window: HWND) {
    let Some((source, surface, display_count, has_selection, stretch, paused)) = PREVIEW.with(|preview| {
        let preview = preview.borrow();
        let preview = preview.as_ref()?;
        if preview.changing_window_mode {
            return None;
        }
        let source = preview.displays.iter().find(|display| display.matches_source(preview.settings.source.as_deref()));
        let surface = preview.capture.as_ref().map(|capture| (capture.window, capture.source_bounds));
        Some((source.cloned(), surface, preview.displays.len(), preview.settings.source.is_some(),
            preview.settings.stretch, preview.paused))
    }) else {
        return;
    };

    if IsIconic(window).as_bool() || !IsWindowVisible(window).as_bool() {
        if !paused {
            stop_capture();
        }
        return;
    }

    if paused {
        if let Some((child, source_bounds)) = surface {
            let mut client = RECT::default();
            if GetClientRect(window, &mut client).is_ok() {
                resize_video(child, image_rect(client, source_bounds, stretch));
            }
        }
        return;
    }

    let Some(source) = source else {
        stop_capture();
        let status = if has_selection {
            PreviewStatus::Disconnected
        } else if display_count < 2 {
            PreviewStatus::ConnectDisplay
        } else {
            PreviewStatus::SelectDisplay
        };
        set_status(window, status);
        return;
    };

    let mut window_rect = RECT::default();
    let mut client = RECT::default();
    if GetWindowRect(window, &mut window_rect).is_err() || GetClientRect(window, &mut client).is_err() {
        return;
    }
    let bounds = source.rect;
    let overlaps_source = if IsZoomed(window).as_bool() {
        // The invisible resize frame of a maximized window can cross a display edge.
        MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) == source.h
    } else {
        window_rect.left < bounds.right && window_rect.right > bounds.left
            && window_rect.top < bounds.bottom && window_rect.bottom > bounds.top
    };
    if overlaps_source {
        stop_capture();
        set_status(window, PreviewStatus::MovePreview);
        return;
    }

    let rect = image_rect(client, bounds, stretch);
    if let Some((child, _)) = surface {
        resize_video(child, rect);
        return;
    }
    match Capture::start(window, &source, rect) {
        Ok(capture) => {
            PREVIEW.with(|preview| preview.borrow_mut().as_mut().unwrap().capture = Some(capture));
            set_status(window, PreviewStatus::Live);
        }
        Err(error) => set_status(window, PreviewStatus::CaptureFailed(error.code().0 as u32)),
    }
}

unsafe extern "system" fn video_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if message == WM_NCHITTEST && is_frameless_windowed() {
        // The image is view-only. Let the parent handle drags and right-clicks.
        return LRESULT(HTTRANSPARENT as isize);
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe extern "system" fn preview_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_NCCALCSIZE if is_frameless_windowed() => {
            if IsZoomed(window).as_bool() {
                // A maximized frameless window should still leave room for the taskbar.
                let client = if wparam.0 == 0 {
                    &mut *(lparam.0 as *mut RECT)
                } else {
                    &mut (*(lparam.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0]
                };
                let monitor = MonitorFromRect(client, MONITOR_DEFAULTTONEAREST);
                let mut info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(monitor, &mut info).as_bool() {
                    *client = info.rcWork;
                }
            }
            LRESULT(0)
        }
        WM_NCHITTEST if is_frameless_windowed() => frameless_hit_test(window, screen_point(lparam)),
        WM_NCRBUTTONDOWN if is_frameless_windowed() => LRESULT(0),
        WM_NCRBUTTONUP | WM_CONTEXTMENU if is_frameless_windowed() => {
            let _ = show_context_menu(window, lparam);
            LRESULT(0)
        }
        WM_PRESENT_STATUS => {
            let current = PREVIEW.with(|preview| {
                preview.borrow().as_ref().is_some_and(|preview| {
                    !preview.paused && preview.capture.as_ref()
                        .is_some_and(|capture| capture.id == wparam.0)
                })
            });
            if current {
                let status = if lparam.0 == 0 {
                    PreviewStatus::Live
                } else {
                    PreviewStatus::FrameError(lparam.0 as u32)
                };
                set_status(window, status);
            }
            LRESULT(0)
        }
        WM_SIZE | WM_MOVE => {
            remember_window_bounds(window);
            update_capture(window);
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            let paused = PREVIEW.with(|preview| preview.borrow().as_ref().map(|preview| preview.paused));
            if let Some(paused) = paused {
                if !paused {
                    stop_capture();
                }
                let displays = monitors();
                PREVIEW.with(|preview| {
                    let mut preview = preview.borrow_mut();
                    let preview = preview.as_mut().unwrap();
                    preview.displays = displays;
                    preview.check_placement_on_restore = true;
                });
                if is_full_screen() && !IsIconic(window).as_bool() {
                    if let Ok(rect) = full_screen_rect(window) {
                        let _ = apply_full_screen_rect(window, rect);
                    }
                }
                remember_window_bounds(window);
                replace_menu(window);
                update_capture(window);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xffff;
            if id == ID_ALWAYS_ON_TOP {
                let enabled = PREVIEW.with(|preview| !preview.borrow().as_ref().unwrap().settings.always_on_top);
                let position = if enabled { HWND_TOPMOST } else { HWND_NOTOPMOST };
                if SetWindowPos(window, position, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE).is_ok() {
                    PREVIEW.with(|preview| preview.borrow_mut().as_mut().unwrap().settings.always_on_top = enabled);
                    replace_menu(window);
                }
            } else if id == ID_SCALING {
                PREVIEW.with(|preview| {
                    let mut preview = preview.borrow_mut();
                    let preview = preview.as_mut().unwrap();
                    preview.settings.stretch = !preview.settings.stretch;
                });
                replace_menu(window);
                update_capture(window);
            } else if id == ID_MAXIMIZE_RESTORE {
                let command = if IsZoomed(window).as_bool() { SW_RESTORE } else { SW_MAXIMIZE };
                let _ = ShowWindow(window, command);
            } else if id == ID_FULL_SCREEN {
                let _ = toggle_full_screen(window);
            } else if id == ID_FRAMELESS {
                let _ = toggle_frameless(window);
            } else if id == ID_MINIMIZE {
                let _ = ShowWindow(window, SW_MINIMIZE);
            } else if id == ID_CLOSE {
                let _ = PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0));
            } else if id == ID_PLAY_PAUSE {
                let (paused, feed) = PREVIEW.with(|preview| {
                    let mut preview = preview.borrow_mut();
                    let preview = preview.as_mut().unwrap();
                    preview.paused = !preview.paused;
                    let feed = preview.capture.as_mut().and_then(|capture| capture.feed.take());
                    (preview.paused, feed)
                });
                drop(feed);
                if paused {
                    set_status(window, PreviewStatus::Paused);
                } else {
                    // Play starts a new feed on a new video surface.
                    stop_capture();
                }
                replace_menu(window);
                update_capture(window);
            } else if let Some(language) = id.checked_sub(ID_FIRST_LANGUAGE)
                .and_then(|index| Language::ALL.get(index)).copied()
            {
                let changed = PREVIEW.with(|preview| {
                    let mut preview = preview.borrow_mut();
                    let preview = preview.as_mut().unwrap();
                    if preview.settings.language == language {
                        return false;
                    }
                    preview.settings.language = language;
                    true
                });
                if changed {
                    replace_menu(window);
                    refresh_status_title(window);
                }
            } else if id >= ID_FIRST_DISPLAY {
                let changed = PREVIEW.with(|preview| {
                    let mut preview = preview.borrow_mut();
                    let preview = preview.as_mut().unwrap();
                    let Some(display) = preview.displays.get(id - ID_FIRST_DISPLAY) else { return false };
                    if display.matches_source(preview.settings.source.as_deref()) {
                        return false;
                    }
                    preview.settings.source = Some(display.source_id().to_owned());
                    true
                });
                if changed {
                    stop_capture();
                    replace_menu(window);
                    update_capture(window);
                }
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let can_resize = PREVIEW.with(|preview| {
                preview.borrow().as_ref().is_some_and(|preview| {
                    preview.full_screen.is_none() && !preview.changing_window_mode
                })
            });
            if can_resize {
                let rect = &*(lparam.0 as *const RECT);
                let _ = SetWindowPos(window, None, rect.left, rect.top, rect.right - rect.left,
                    rect.bottom - rect.top, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PREVIEW.with(|preview| {
                if let Some(preview) = preview.borrow_mut().as_mut() {
                    if let Err(error) = preview.settings.save() {
                        eprintln!("Could not save DisplayPIP settings: {error}");
                    }
                    if let Some(saved) = preview.full_screen.take() {
                        let _ = DestroyMenu(saved.menu);
                    }
                }
            });
            stop_capture();
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

fn main() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        RoInitialize(RO_INIT_MULTITHREADED)?;
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let icon = LoadIconW(instance, PCWSTR(1usize as *const u16)).unwrap_or_default();
        // The compositor can expose the video surface's background during resize.
        // Use the same black background as the parent so it matches the Fit bars.
        let black = HBRUSH(GetStockObject(BLACK_BRUSH).0);
        let video_class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(video_proc),
            hInstance: instance,
            lpszClassName: w!("DisplayPIPVideo"),
            hbrBackground: black,
            ..Default::default()
        };
        if RegisterClassExW(&video_class) == 0 {
            return Err(Error::from_win32());
        }
        let window_class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(preview_proc),
            hInstance: instance,
            hIcon: icon,
            hIconSm: icon,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: w!("DisplayPIP"),
            hbrBackground: black,
            ..Default::default()
        };
        if RegisterClassExW(&window_class) == 0 {
            return Err(Error::from_win32());
        }

        let displays = monitors();
        let mut settings = Settings::load();
        if settings.source.is_none() && displays.len() == 2 {
            settings.source = displays.iter().find(|display| !display.primary)
                .map(|display| display.source_id().to_owned());
        }
        let dpi = GetDpiForSystem().max(96) as i32;
        let placement = window_placement(settings.bounds, &displays, dpi);
        let (x, y, width, height) = placement.and_then(|rect| {
            window_size(rect).map(|(width, height)| (rect.left, rect.top, width, height))
        }).unwrap_or((CW_USEDEFAULT, CW_USEDEFAULT, 360 * dpi / 96, 250 * dpi / 96));
        let extended_style = if settings.always_on_top {
            WS_EX_APPWINDOW | WS_EX_TOPMOST
        } else {
            WS_EX_APPWINDOW
        };
        let window = CreateWindowExW(
            extended_style,
            w!("DisplayPIP"),
            w!("DisplayPIP"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            x, y, width, height, None, None, instance, None,
        )?;
        PREVIEW.with(|preview| {
            *preview.borrow_mut() = Some(Preview {
                displays, capture: None, settings, check_placement_on_restore: false, paused: false,
                full_screen: None, changing_window_mode: false, status: PreviewStatus::Live,
                frameless: false,
            });
        });
        refresh_menu(window)?;
        let _ = ShowWindow(window, SW_SHOW);
        remember_window_bounds(window);
        update_capture(window);

        let mut message = MSG::default();
        loop {
            match GetMessageW(&mut message, None, 0, 0).0 {
                -1 => return Err(Error::from_win32()),
                0 => break,
                _ => {
                    if message.message == WM_KEYDOWN
                        && (message.wParam.0 == usize::from(VK_F11.0)
                            || (message.wParam.0 == usize::from(VK_ESCAPE.0) && is_full_screen()))
                    {
                        // Ignore key repeat so holding F11 does not repeatedly change modes.
                        if message.lParam.0 & (1 << 30) == 0 {
                            let _ = toggle_full_screen(window);
                        }
                        continue;
                    }
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
    Ok(())
}
