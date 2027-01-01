//! The menu seen and heard: a window of ours over the game's, and the keys.
//!
//! The window takes neither the mouse nor the keyboard, and nothing of the game's drawing is touched. It is shown only
//! while a window of this very process is in front. It has an owner (hidden), so that a launcher that looks for the
//! game's own window does not take it for it.

use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, MapVirtualKeyW, MAPVK_VSC_TO_VK};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::config::{key_name, Config};
use crate::flight::Wish;
use crate::game::{self, Said, Toggle};
use crate::menu::{Asked, Key, Menu, View};

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

const fn rgb(r: u32, g: u32, b: u32) -> COLORREF {
    r | g << 8 | b << 16
}
const BACK: COLORREF = rgb(18, 16, 26);
const HEAD: COLORREF = rgb(214, 62, 130);
const CHOSEN: COLORREF = rgb(58, 44, 84);
const TEXT: COLORREF = rgb(236, 234, 242);
const DIM: COLORREF = rgb(160, 154, 178);
const LIT: COLORREF = rgb(94, 220, 150);
const REFUSED: COLORREF = rgb(255, 170, 90);

/// What is drawn: the menu if it is open, the line of numbers if it is asked, the last word.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub menu: Option<View>,
    pub line: Option<String>,
    pub word: Option<String>,
    /// The last word says why something was not done.
    pub refused: bool,
    pub help: String,
}

const WIDTH: i32 = 460;
const ROW: i32 = 26;
const PAD: i32 = 12;

/// The size of what is shown, before the scale.
fn size(s: &Shown, line_width: i32) -> (i32, i32) {
    let menu = s.menu.as_ref().map_or(0, |v| 40 + v.rows.len() as i32 * ROW + 2 * PAD + 22);
    let lines = i32::from(s.line.is_some()) + i32::from(s.word.is_some());
    (if s.menu.is_some() { WIDTH } else { 0 }.max(line_width + 2 * PAD), menu + lines * (ROW + 2))
}

/// The things a drawing needs, for one scale.
pub struct Pens {
    scale: f32,
    font: HFONT,
    small: HFONT,
}

impl Pens {
    pub fn new(scale: f32) -> Pens {
        let face = wide("Segoe UI");
        let font = |height: f32, weight: u32| {
            // SAFETY: a font by its measures and its name.
            unsafe {
                CreateFontW(-(height * scale) as i32, 0, 0, 0, weight as i32, 0, 0, 0, DEFAULT_CHARSET as u32, 0, 0, CLEARTYPE_QUALITY as u32, 0, face.as_ptr())
            }
        };
        Pens { scale, font: font(16.0, FW_SEMIBOLD), small: font(13.0, FW_NORMAL) }
    }

    fn px(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round() as i32
    }

    unsafe fn width(&self, dc: HDC, text: &str) -> i32 {
        let (t, mut s): (Vec<u16>, SIZE) = (wide(text), std::mem::zeroed());
        SelectObject(dc, self.small);
        GetTextExtentPoint32W(dc, t.as_ptr(), t.len() as i32 - 1, &mut s);
        (s.cx as f32 / self.scale).ceil() as i32
    }

    /// The size in pixels of what is shown.
    pub unsafe fn measure(&self, dc: HDC, s: &Shown) -> (i32, i32) {
        let widest = [&s.line, &s.word].into_iter().flatten().map(|t| self.width(dc, t)).max().unwrap_or(0);
        let (w, h) = size(s, widest);
        (self.px(w), self.px(h))
    }

    unsafe fn fill(&self, dc: HDC, r: RECT, colour: COLORREF) {
        let brush = CreateSolidBrush(colour);
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    }

    unsafe fn write(&self, dc: HDC, font: HFONT, colour: COLORREF, mut r: RECT, text: &str, how: u32) {
        // With its end: an empty text without one is read where there is nothing.
        let t = wide(text);
        SelectObject(dc, font);
        SetTextColor(dc, colour);
        DrawTextW(dc, t.as_ptr(), -1, &mut r, how | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
    }

    /// Draws all of it on `dc`, `w` pixels wide.
    pub unsafe fn draw(&self, dc: HDC, s: &Shown, w: i32, h: i32) {
        SetBkMode(dc, TRANSPARENT as i32);
        self.fill(dc, RECT { left: 0, top: 0, right: w, bottom: h }, BACK);
        let (pad, row) = (self.px(PAD), self.px(ROW));
        let mut top = 0;
        if let Some(v) = &s.menu {
            let head = RECT { left: 0, top: 0, right: w, bottom: self.px(40) };
            self.fill(dc, head, HEAD);
            let inside = RECT { left: pad, right: w - pad, ..head };
            self.write(dc, self.font, TEXT, inside, &v.title, DT_LEFT);
            self.write(dc, self.small, TEXT, inside, &v.count, DT_RIGHT);
            top = head.bottom + pad;
            for r in &v.rows {
                let all = RECT { left: 0, top, right: w, bottom: top + row };
                if r.chosen {
                    self.fill(dc, all, CHOSEN);
                    self.fill(dc, RECT { right: self.px(4), ..all }, HEAD);
                }
                let taken = if r.right.is_empty() { 0 } else { self.px(self.width(dc, &r.right) + 10) };
                self.write(dc, self.font, TEXT, RECT { left: pad, right: w - pad - taken, ..all }, &r.label, DT_LEFT);
                self.write(dc, self.small, if r.lit { LIT } else { DIM }, RECT { left: pad, right: w - pad, ..all }, &r.right, DT_RIGHT);
                top += row;
            }
            top += pad;
            self.write(dc, self.small, DIM, RECT { left: pad, top: top - self.px(4), right: w - pad, bottom: top + self.px(18) }, &s.help, DT_LEFT);
            top += self.px(22);
        }
        for (text, colour) in [(&s.word, if s.refused { REFUSED } else { LIT }), (&s.line, TEXT)] {
            if let Some(t) = text {
                self.write(dc, self.small, colour, RECT { left: pad, top, right: w - pad, bottom: top + row }, t, DT_LEFT);
                top += self.px(ROW + 2);
            }
        }
    }
}

impl Drop for Pens {
    fn drop(&mut self) {
        // SAFETY: the two are ours.
        unsafe {
            DeleteObject(self.font);
            DeleteObject(self.small);
        }
    }
}

/// Keys that repeat while held: at once, after a while, then quickly.
#[derive(Default)]
struct Repeat {
    since: Option<(Instant, u32)>,
}

impl Repeat {
    fn pressed(&mut self, down: bool, now: Instant) -> bool {
        if !down {
            self.since = None;
            return false;
        }
        let (began, times) = *self.since.get_or_insert((now, 0));
        let due = if times == 0 { Duration::ZERO } else { Duration::from_millis(350 + 60 * u64::from(times)) };
        let fires = now - began >= due;
        if fires {
            self.since = Some((began, times + 1));
        }
        fires
    }
}

fn down(vk: u16) -> bool {
    // SAFETY: the state of a key.
    unsafe { GetAsyncKeyState(i32::from(vk)) < 0 }
}

/// The keypad's and, if asked, the usual ones.
const KEYS: [(Key, u16, u16); 6] =
    [(Key::Up, 0x68, 0x26), (Key::Down, 0x62, 0x28), (Key::Left, 0x64, 0x25), (Key::Right, 0x66, 0x27), (Key::Enter, 0x65, 0x0D), (Key::Back, 0x60, 0x08)];

/// The window of this process that is in front, if one is.
fn in_front() -> Option<HWND> {
    // SAFETY: questions to the system.
    unsafe {
        let front = GetForegroundWindow();
        let mut pid = 0;
        (!front.is_null() && GetWindowThreadProcessId(front, &mut pid) != 0 && pid == GetCurrentProcessId()).then_some(front)
    }
}

/// The keys of the flight, by their place on the keyboard (W A S D on a QWERTY, Z Q S D on an AZERTY).
fn fly_keys() -> [u16; 4] {
    // SAFETY: a question on the keyboard's layout.
    [0x11, 0x1F, 0x1E, 0x20].map(|scan| unsafe { MapVirtualKeyW(scan, MAPVK_VSC_TO_VK) } as u16)
}

fn wish(keys: &[u16; 4]) -> Wish {
    let way = |plus: u16, minus: u16| f32::from(i8::from(down(plus)) - i8::from(down(minus)));
    Wish { ahead: way(keys[0], keys[1]), right: way(keys[3], keys[2]), up: way(0x20, 0x11), faster: down(0x10) }
}

unsafe extern "system" fn window(w: HWND, message: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match message {
        WM_NCHITTEST => HTTRANSPARENT as LRESULT,
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_ERASEBKGND => 1,
        _ => DefWindowProcW(w, message, a, b),
    }
}

/// Our window, hidden at first.
unsafe fn make() -> Option<HWND> {
    let (class, module) = (wide("CtaTrainer"), GetModuleHandleW(std::ptr::null()));
    let c = WNDCLASSW { lpfnWndProc: Some(window), hInstance: module, lpszClassName: class.as_ptr(), ..std::mem::zeroed() };
    if RegisterClassW(&c) == 0 {
        return None;
    }
    let null = std::ptr::null_mut();
    let owner = CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0, null, null, module, std::ptr::null());
    let how = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
    let w = CreateWindowExW(how, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 1, 1, owner, null, module, std::ptr::null());
    if owner.is_null() || w.is_null() {
        return None;
    }
    SetLayeredWindowAttributes(w, 0, 232, LWA_ALPHA);
    Some(w)
}

/// Draws what is shown on our window, over the game's `front`.
unsafe fn paint(w: HWND, front: HWND, s: &Shown, pens: &mut Pens) {
    let mut r: RECT = std::mem::zeroed();
    GetClientRect(front, &mut r);
    let mut corner = std::mem::zeroed();
    ClientToScreen(front, &mut corner);
    let scale = ((r.bottom - r.top) as f32 / 1080.0).clamp(0.75, 2.5);
    if (scale - pens.scale).abs() > 0.01 {
        *pens = Pens::new(scale);
    }
    let dc = GetDC(w);
    let (wide, high) = pens.measure(dc, s);
    let at = pens.px(24);
    SetWindowPos(w, HWND_TOPMOST, corner.x + at, corner.y + at, wide, high, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    let (back, bitmap) = (CreateCompatibleDC(dc), CreateCompatibleBitmap(dc, wide, high));
    let before = SelectObject(back, bitmap);
    pens.draw(back, s, wide, high);
    BitBlt(dc, 0, 0, wide, high, back, 0, 0, SRCCOPY);
    SelectObject(back, before);
    DeleteObject(bitmap);
    DeleteDC(back);
    ReleaseDC(w, dc);
}

/// The menu, until the program ends. `log` writes a line of the log; `keep` writes the places kept.
pub fn run(config: &Config, mut menu: Menu, log: impl Fn(&str), keep: impl Fn(&crate::config::Kept)) {
    // SAFETY: a window of ours, on this thread.
    let Some(w) = (unsafe { make() }) else { return log("la fenêtre du menu n'a pas pu être faite : pas de menu") };
    let help = format!("flèches/croix   Entrée/X valider   Retour/O   {} ou L3+R3", key_name(config.open));
    let (mut open, mut opener, mut repeats) = (false, false, [const { Repeat { since: None } }; KEYS.len()]);
    let mut word: Option<(String, bool, Instant)> = None;
    let mut last = (Shown::default(), 0isize, RECT { left: 0, top: 0, right: 0, bottom: 0 });
    let mut pens = Pens::new(1.0);
    let keys = fly_keys();
    let xbox = crate::pad::Xbox::new();
    crate::pad::watch();
    let mut pad_said = 0u32;
    // The controls stay held off a moment after the menu closes, so the button that closed it does nothing in the game.
    let mut closed: Option<Instant> = None;
    loop {
        std::thread::sleep(Duration::from_millis(15));
        // SAFETY: this thread's own messages.
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&m);
            }
        }
        let now = Instant::now();
        let pad_read = crate::pad::SONY_READ.load(std::sync::atomic::Ordering::Relaxed);
        if pad_read != pad_said {
            pad_said = pad_read;
            log(&if pad_read == u32::MAX { "manette PlayStation vue, mais pas lisible".to_string() } else { format!("manette PlayStation lue ({pad_read:04x})") });
        }
        for said in game::take_said() {
            match said {
                Said::Done(t) => {
                    log(&t);
                    word = Some((t, false, now));
                }
                Said::Failed(t) => {
                    log(&format!("REFUSE : {t}"));
                    word = Some((t, true, now));
                }
                Said::Note(t) => log(&t),
                Said::Saved(slot, at) => {
                    menu.kept[slot] = Some(at);
                    keep(&menu.kept);
                }
            }
        }
        let front = in_front();
        let pad = if front.is_some() { crate::pad::held(&xbox) } else { 0 };
        let pressed = front.is_some() && (down(config.open) || pad & crate::pad::OPEN != 0);
        if pressed && !opener {
            open = !open;
        }
        opener = pressed;
        for (i, ((key, keypad, usual), repeat)) in KEYS.iter().zip(&mut repeats).enumerate() {
            let held = open && front.is_some() && (down(*keypad) || config.arrows && down(*usual) || pad & (1 << i) != 0);
            if !repeat.pressed(held, now) || (matches!(key, Key::Enter | Key::Back) && repeat.since.is_some_and(|s| s.1 > 1)) {
                continue;
            }
            match menu.press(*key, game::is_on) {
                Asked::Nothing => {}
                Asked::Close => open = false,
                Asked::Say(t) => word = Some((t, true, now)),
                Asked::Cmd(cmd) => {
                    // Written before it is done: if the game stops there, the log's last line says on what.
                    log(&format!("demandé : {cmd:?}"));
                    if game::broken() {
                        word = Some(("le menu s'est arrêté après une erreur : relance le jeu".into(), true, now));
                    } else if game::updates() == 0 {
                        word = Some(("le jeu n'est pas encore prêt".into(), true, now));
                    } else {
                        game::ask(cmd);
                    }
                }
            }
        }
        game::wish(if front.is_some() && game::is_on(Toggle::Fly) { wish(&keys) } else { Wish::default() });
        if open {
            closed = Some(now);
        }
        let held_off = config.block && front.is_some() && (open || closed.is_some_and(|at| now - at < Duration::from_millis(400)));
        game::BLOCKED.store(u8::from(held_off), std::sync::atomic::Ordering::Relaxed);
        game::LOOKING.store(open || menu.line, std::sync::atomic::Ordering::Relaxed);
        word = word.filter(|(_, _, at)| at.elapsed() < Duration::from_secs(5));
        let shown = Shown {
            menu: open.then(|| menu.view(game::is_on)),
            line: (open || menu.line).then(|| game::seen().map_or("en attente du jeu".into(), |s| s.line())),
            word: word.as_ref().map(|w| w.0.clone()),
            refused: word.as_ref().is_some_and(|w| w.1),
            help: help.clone(),
        };
        // SAFETY: our window and the game's, on this thread.
        unsafe {
            match front.filter(|_| shown.menu.is_some() || shown.line.is_some() || shown.word.is_some()) {
                Some(front) => {
                    let mut r: RECT = std::mem::zeroed();
                    GetWindowRect(front, &mut r);
                    let same = |a: &RECT, b: &RECT| (a.left, a.top, a.right, a.bottom) == (b.left, b.top, b.right, b.bottom);
                    if last.0 != shown || last.1 != front as isize || !same(&last.2, &r) {
                        paint(w, front, &shown, &mut pens);
                        last = (shown, front as isize, r);
                    }
                }
                None if last.1 != 0 => {
                    ShowWindow(w, SW_HIDE);
                    last.1 = 0;
                }
                None => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_key_repeats_after_a_while() {
        let (mut r, t) = (Repeat::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        let fired: Vec<u64> = (0..100).map(|i| i * 10).filter(|ms| r.pressed(true, at(*ms))).collect();
        assert_eq!(fired[..4], [0, 410, 470, 530]);
        assert!(!r.pressed(false, at(1000)) && r.pressed(true, at(1010)));
    }

    #[test]
    fn what_is_shown_has_room() {
        assert_eq!(size(&Shown::default(), 0).1, 0);
        let menu = Shown { menu: Some(Menu::new(Default::default(), false).view(|_| false)), ..Shown::default() };
        let (w, h) = size(&menu, 0);
        assert_eq!((w, h), (WIDTH, 40 + 7 * ROW + 24 + 22));
        assert_eq!(size(&Shown { line: Some("x".into()), ..menu }, 600), (624, h + ROW + 2));
    }

    /// Draws the menu in memory, with no window, and with `CTA_TRAINER_IMAGE=<file.bmp>` keeps it to be looked at.
    #[test]
    fn the_menu_draws_in_memory() {
        let mut menu = Menu::new(Default::default(), true);
        menu.press(Key::Enter, |_| false);
        for _ in 0..3 {
            menu.press(Key::Down, |_| false);
        }
        let s = Shown {
            menu: Some(menu.view(|t| t == Toggle::God)),
            line: Some("X -793.0  Y 5525.0  Z 12.4   cap 271°   19:30   Orage (automne)   2 étoiles   58 màj/s".into()),
            word: Some("Invincible : activé".into()),
            refused: false,
            help: "8/2 choisir   4/6 changer   5 valider   0 retour   F12 fermer".into(),
        };
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let pens = Pens::new(1.0);
            let (w, h) = pens.measure(dc, &s);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            assert!(!dc.is_null() && !bits.is_null(), "{w} x {h}");
            SelectObject(dc, bitmap);
            pens.draw(dc, &s, w, h);
            GdiFlush();
            let pixels = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
            assert!(pixels.chunks(4).any(|p| p[..3] == [130, 62, 214]) && pixels.chunks(4).any(|p| p[..3] == [26, 16, 18]));
            if let Some(path) = std::env::var_os("CTA_TRAINER_IMAGE") {
                let mut file = b"BM".to_vec();
                file.extend((54 + pixels.len() as u32).to_le_bytes());
                file.extend([0; 4]);
                file.extend(54u32.to_le_bytes());
                file.extend(std::slice::from_raw_parts(&raw const info.bmiHeader as *const u8, 40));
                file.extend(pixels);
                std::fs::write(path, file).unwrap();
            }
            DeleteObject(bitmap);
            DeleteDC(dc);
        }
    }
}
