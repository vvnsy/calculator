use std::collections::HashMap;
use std::ffi::c_void;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::calc::{format_result, AngleMode, Calculator};

#[derive(Clone, Copy, PartialEq)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

impl Rgb {
    fn cr(self) -> u32 {
        (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16)
    }
}

fn hex(s: &str) -> Rgb {
    let v = u32::from_str_radix(&s[1..], 16).unwrap();
    Rgb { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 }
}

#[derive(Clone, Copy)]
struct KindColors {
    bg: Rgb,
    hover: Rgb,
    press: Rgb,
    fg: Rgb,
}

#[derive(Clone, Copy)]
struct Colors {
    bg: Rgb,
    panel: Rgb,
    border: Rgb,
    text: Rgb,
    muted: Rgb,
    error: Rgb,
    digit: KindColors,
    op: KindColors,
    clear: KindColors,
    accent: KindColors,
    pill: KindColors,
}

const LIGHT: [&str; 26] = [
    "#f5e9ea", "#ffffff", "#ead9da", "#271111", "#806b6b", "#d92d20",
    "#ffffff", "#fbf1f2", "#f4e3e4", "#271111",
    "#f9e6e7", "#f6d8da", "#f0c9cb", "#d82a1d",
    "#e6edf9", "#d8e4f6", "#c9d8f0", "#1d4ed8",
    "#ed2f30", "#f53b3d", "#c72725", "#ffffff",
    "#ffffff", "#f9eeee", "#f3e1e2", "#513738",
];
const DARK: [&str; 26] = [
    "#190f10", "#271819", "#402a2b", "#f3f6fb", "#a68a8b", "#ff6b6b",
    "#331f20", "#3f282a", "#4e3235", "#f3f6fb",
    "#441d1f", "#5a2528", "#702e30", "#ff9d9f",
    "#1d2c44", "#253a5a", "#2e4670", "#9dc0ff",
    "#f63b44", "#f84b55", "#e02f34", "#ffffff",
    "#2c1b1c", "#392325", "#472c2e", "#ddc6c7",
];

fn build_colors(p: &[&str; 26]) -> Colors {
    let kc = |i: usize| KindColors { bg: hex(p[i]), hover: hex(p[i + 1]), press: hex(p[i + 2]), fg: hex(p[i + 3]) };
    Colors {
        bg: hex(p[0]),
        panel: hex(p[1]),
        border: hex(p[2]),
        text: hex(p[3]),
        muted: hex(p[4]),
        error: hex(p[5]),
        digit: kc(6),
        op: kc(10),
        clear: kc(14),
        accent: kc(18),
        pill: kc(22),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BKind {
    Digit,
    Op,
    Clear,
    Accent,
}

struct Btn {
    label: &'static str,
    token: &'static str,
    kind: BKind,
}

const BUTTONS: [Btn; 25] = [
    Btn { label: "C", token: "C", kind: BKind::Clear },
    Btn { label: "⌫", token: "⌫", kind: BKind::Clear },
    Btn { label: "(", token: "(", kind: BKind::Op },
    Btn { label: ")", token: ")", kind: BKind::Op },
    Btn { label: "÷", token: "/", kind: BKind::Op },
    Btn { label: "7", token: "7", kind: BKind::Digit },
    Btn { label: "8", token: "8", kind: BKind::Digit },
    Btn { label: "9", token: "9", kind: BKind::Digit },
    Btn { label: "√", token: "sqrt(", kind: BKind::Op },
    Btn { label: "×", token: "*", kind: BKind::Op },
    Btn { label: "4", token: "4", kind: BKind::Digit },
    Btn { label: "5", token: "5", kind: BKind::Digit },
    Btn { label: "6", token: "6", kind: BKind::Digit },
    Btn { label: "x²", token: "^2", kind: BKind::Op },
    Btn { label: "−", token: "-", kind: BKind::Op },
    Btn { label: "1", token: "1", kind: BKind::Digit },
    Btn { label: "2", token: "2", kind: BKind::Digit },
    Btn { label: "3", token: "3", kind: BKind::Digit },
    Btn { label: "π", token: "π", kind: BKind::Op },
    Btn { label: "+", token: "+", kind: BKind::Op },
    Btn { label: "0", token: "0", kind: BKind::Digit },
    Btn { label: ".", token: ".", kind: BKind::Digit },
    Btn { label: "^", token: "^", kind: BKind::Op },
    Btn { label: "%", token: "%", kind: BKind::Op },
    Btn { label: "=", token: "=", kind: BKind::Accent },
];

fn is_operator_token(t: &str) -> bool {
    matches!(t, "%" | "*" | "+" | "-" | "/" | "^" | "^2")
}

fn is_key_char(c: char) -> bool {
    c.is_ascii_digit() || ".+-*/()^%,".contains(c) || c.is_ascii_alphabetic() || c == '_'
}

fn pretty_text(s: &str) -> String {
    s.replace('*', "×").replace('/', "÷").replace('-', "−").replace("sqrt(", "√(").replace("^2", "²")
}

#[derive(Clone, Copy, Default)]
struct R {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl R {
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

struct Layout {
    theme: R,
    card: R,
    status: R,
    entry: R,
    buttons: [R; 25],
}

struct App {
    hwnd: HWND,
    theme_dark: bool,
    colors: Colors,
    calc: Calculator,
    tokens: Vec<String>,
    just_evaluated: bool,
    status_text: String,
    status_is_error: bool,
    display_text: String,
    hover_btn: Option<usize>,
    press_btn: Option<usize>,
    hover_theme: bool,
    press_theme: bool,
    tracking: bool,
    scale: f64,
    fonts: HashMap<(i32, u8, bool), HFONT>,
    big_icon: HICON,
    small_icon: HICON,
}

static mut APP: *mut App = std::ptr::null_mut();

fn app() -> &'static mut App {
    unsafe { &mut *APP }
}

fn settings_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(std::path::PathBuf::from(base).join("py-calculator").join("settings.json"))
}

fn load_theme() -> bool {
    if let Some(p) = settings_path() {
        if let Ok(text) = std::fs::read_to_string(p) {
            if let Some(i) = text.find("\"theme\"") {
                let rest = &text[i + 7..];
                if let Some(c) = rest.find(':') {
                    let rest = rest[c + 1..].trim_start();
                    if rest.starts_with("\"dark\"") {
                        return true;
                    }
                    if rest.starts_with("\"light\"") {
                        return false;
                    }
                }
            }
        }
    }
    system_prefers_dark()
}

fn system_prefers_dark() -> bool {
    unsafe {
        let sub: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize".encode_utf16().chain(std::iter::once(0)).collect();
        let name: Vec<u16> = "AppsUseLightTheme".encode_utf16().chain(std::iter::once(0)).collect();
        let mut val: u32 = 1;
        let mut size: u32 = 4;
        let rc = RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), &mut val as *mut u32 as *mut c_void, &mut size);
        if rc == 0 {
            return val == 0;
        }
    }
    false
}

fn save_theme(dark: bool) {
    if let Some(p) = settings_path() {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body = format!("{{\"theme\": \"{}\"}}", if dark { "dark" } else { "light" });
        let _ = std::fs::write(p, body);
    }
}

impl App {
    fn ui_px(&self, v: f64) -> i32 {
        (v * self.scale).round() as i32
    }

    fn font_px(&self, pt: f64) -> i32 {
        (pt * 96.0 / 72.0 * self.scale).round() as i32
    }

    fn layout(&self, cw: i32, ch: i32) -> Layout {
        let s = self.scale;
        let px = |v: f64| -> i32 { (v * s).round() as i32 };
        let header_x = px(20.0);
        let header_y = px(14.0);
        let header_w = cw - px(40.0);
        let theme = R { x: header_x + header_w - px(118.0), y: header_y, w: px(118.0), h: px(30.0) };
        let card = R { x: px(16.0), y: px(54.0), w: cw - px(32.0), h: px(150.0) };
        let pad_x = px(18.0);
        let status = R { x: card.x + pad_x, y: card.y + px(14.0), w: card.w - 2 * pad_x, h: px(20.0) };
        let entry = R { x: card.x + pad_x, y: card.y + px(36.0), w: card.w - 2 * pad_x, h: card.h - px(36.0) - px(16.0) };
        let pad = R { x: px(14.0), y: px(216.0), w: cw - px(28.0), h: ch - px(232.0) };
        let mut buttons = [R::default(); 25];
        let cellw = pad.w as f64 / 5.0;
        let cellh = pad.h as f64 / 5.0;
        let m = px(4.0) as f64;
        for r in 0..5 {
            for c in 0..5 {
                let x1 = pad.x as f64 + c as f64 * cellw + m;
                let x2 = pad.x as f64 + (c as f64 + 1.0) * cellw - m;
                let y1 = pad.y as f64 + r as f64 * cellh + m;
                let y2 = pad.y as f64 + (r as f64 + 1.0) * cellh - m;
                let x1 = x1.round() as i32;
                let y1 = y1.round() as i32;
                buttons[r * 5 + c] = R { x: x1, y: y1, w: x2.round() as i32 - x1, h: y2.round() as i32 - y1 };
            }
        }
        Layout { theme, card, status, entry, buttons }
    }

    fn fit_pt(text: &str) -> f64 {
        let n = text.chars().count();
        if n <= 16 {
            26.0
        } else if n <= 24 {
            22.0
        } else if n <= 34 {
            19.0
        } else {
            16.0
        }
    }

    fn status_pretty(&self) -> String {
        pretty_text(&self.tokens.concat())
    }

    fn refresh(&mut self) {
        let text = self.status_pretty();
        if text == self.display_text {
            return;
        }
        self.display_text = text;
    }

    fn set_status(&mut self, text: &str, is_error: bool) {
        if self.status_text == text && self.status_is_error == is_error {
            return;
        }
        self.status_text = text.to_string();
        self.status_is_error = is_error;
    }

    fn insert(&mut self, token: &str) {
        if self.just_evaluated {
            if token == ")" {
                return;
            }
            if !is_operator_token(token) {
                self.tokens.clear();
            }
            self.just_evaluated = false;
        }
        self.tokens.push(token.to_string());
        self.refresh();
        self.set_status("", false);
    }

    fn evaluate(&mut self) {
        let expr = self.tokens.concat();
        if expr.trim().is_empty() {
            return;
        }
        let pretty_expr = pretty_text(&expr);
        self.calc.angle_mode = AngleMode::Rad;
        match self.calc.evaluate(&expr) {
            Ok(value) => {
                self.calc.ans = value.clone();
                let text = format_result(&value);
                self.set_status(&format!("{} =", pretty_expr), false);
                self.tokens = vec![text];
                self.just_evaluated = true;
                self.refresh();
            }
            Err(m) => {
                self.set_status(&format!("Ошибка: {}", m), true);
            }
        }
    }

    fn press(&mut self, key: &str) {
        let token: String = match key {
            "C" => {
                self.tokens.clear();
                self.just_evaluated = false;
                self.refresh();
                self.set_status("", false);
                return;
            }
            "⌫" => {
                if self.just_evaluated {
                    self.tokens.clear();
                    self.just_evaluated = false;
                } else if !self.tokens.is_empty() {
                    self.tokens.pop();
                }
                self.refresh();
                self.set_status("", false);
                return;
            }
            "=" => {
                self.evaluate();
                return;
            }
            other => {
                let mut t = other.to_string();
                for b in BUTTONS.iter() {
                    if b.label == other {
                        t = b.token.to_string();
                        break;
                    }
                }
                t
            }
        };
        self.insert(&token);
    }

    fn toggle_theme(&mut self) {
        self.theme_dark = !self.theme_dark;
        self.colors = build_colors(if self.theme_dark { &DARK } else { &LIGHT });
        save_theme(self.theme_dark);
        unsafe {
            InvalidateRect(self.hwnd, std::ptr::null(), 1);
        }
    }

    fn theme_button_parts(&self) -> (&'static str, &'static str) {
        if self.theme_dark {
            ("☀", " Светлая")
        } else {
            ("☾", " Тёмная")
        }
    }

    unsafe fn get_font(&mut self, px: i32, face: u8, bold: bool) -> HFONT {
        let key = (px, face, bold);
        if let Some(&f) = self.fonts.get(&key) {
            return f;
        }
        let name: Vec<u16> = match face {
            0 => "Segoe UI".encode_utf16().chain(std::iter::once(0)).collect(),
            _ => "Segoe UI Symbol".encode_utf16().chain(std::iter::once(0)).collect(),
        };
        let weight = if bold { FW_BOLD } else { FW_NORMAL };
        let f = CreateFontW(-px, 0, 0, 0, weight as i32, 0, 0, 0, DEFAULT_CHARSET as u32, OUT_DEFAULT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, DEFAULT_QUALITY as u32, 0, name.as_ptr());
        self.fonts.insert(key, f);
        f
    }

    unsafe fn text_width(&mut self, hdc: HDC, text: &str, px: i32, face: u8, bold: bool) -> i32 {
        let f = self.get_font(px, face, bold);
        let old = SelectObject(hdc, f);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(hdc, wide.as_ptr(), wide.len() as i32, &mut sz);
        SelectObject(hdc, old);
        sz.cx
    }

    unsafe fn draw_text_aligned(&mut self, hdc: HDC, text: &str, r: R, px: i32, face: u8, bold: bool, color: Rgb, flags: u32) {
        let f = self.get_font(px, face, bold);
        let old = SelectObject(hdc, f);
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, color.cr());
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut rc = RECT { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h };
        DrawTextW(hdc, wide.as_ptr(), wide.len() as i32, &mut rc, flags);
        SelectObject(hdc, old);
    }

    unsafe fn draw_text_at(&mut self, hdc: HDC, text: &str, x: i32, y: i32, px: i32, face: u8, bold: bool, color: Rgb) {
        let f = self.get_font(px, face, bold);
        let old = SelectObject(hdc, f);
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, color.cr());
        let wide: Vec<u16> = text.encode_utf16().collect();
        TextOutW(hdc, x, y, wide.as_ptr(), wide.len() as i32);
        SelectObject(hdc, old);
    }

    unsafe fn round_rect(hdc: HDC, x: i32, y: i32, w: i32, h: i32, radius: f64, fill: Rgb, outline: Option<Rgb>) {
        let brush = CreateSolidBrush(fill.cr());
        let old_brush = SelectObject(hdc, brush);
        let (pen, old_pen) = match outline {
            Some(c) => {
                let p = CreatePen(PS_SOLID, 1, c.cr());
                let op = SelectObject(hdc, p);
                (Some(p), op)
            }
            None => {
                let op = SelectObject(hdc, GetStockObject(NULL_PEN));
                (None, op)
            }
        };
        let d = ((radius * 2.0).round() as i32).max(0);
        RoundRect(hdc, x, y, x + w, y + h, d, d);
        SelectObject(hdc, old_pen);
        if let Some(p) = pen {
            DeleteObject(p);
        }
        SelectObject(hdc, old_brush);
        DeleteObject(brush);
    }

    unsafe fn paint(&mut self, hdc: HDC, cw: i32, ch: i32) {
        let lay = self.layout(cw, ch);
        let c = self.colors;
        // background
        let bg_brush = CreateSolidBrush(c.bg.cr());
        let mut full = RECT { left: 0, top: 0, right: cw, bottom: ch };
        FillRect(hdc, &mut full, bg_brush);
        DeleteObject(bg_brush);

        // title
        let title_px = self.font_px(11.0);
        let title_rect = R { x: self.ui_px(20.0), y: self.ui_px(14.0), w: self.ui_px(180.0), h: self.ui_px(30.0) };
        self.draw_text_aligned(hdc, "Калькулятор", title_rect, title_px, 0, false, c.muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        // theme button (pill)
        {
            let hover = self.hover_theme && self.press_btn.is_none();
            let pressed = self.press_theme;
            let fill = if pressed { c.pill.press } else if self.hover_theme { c.pill.hover } else { c.pill.bg };
            let _ = hover;
            let rad = lay.theme.h as f64 / 2.0;
            Self::round_rect(hdc, lay.theme.x, lay.theme.y, lay.theme.w, lay.theme.h, rad, fill, Some(c.border));
            let (sym, rest) = self.theme_button_parts();
            let fpx = self.font_px(10.0);
            let wsym = self.text_width(hdc, sym, fpx, 1, false);
            let wrest = self.text_width(hdc, rest, fpx, 0, false);
            let total = wsym + wrest;
            let sx = lay.theme.x + (lay.theme.w - total) / 2;
            let f = self.get_font(fpx, 0, false);
            let old = SelectObject(hdc, f);
            let mut tm: TEXTMETRICW = std::mem::zeroed();
            GetTextMetricsW(hdc, &mut tm);
            SelectObject(hdc, old);
            let ty = lay.theme.y + (lay.theme.h - tm.tmHeight) / 2 + if pressed { 1 } else { 0 };
            self.draw_text_at(hdc, sym, sx, ty, fpx, 1, false, c.pill.fg);
            self.draw_text_at(hdc, rest, sx + wsym, ty, fpx, 0, false, c.pill.fg);
        }

        // display card
        Self::round_rect(hdc, lay.card.x, lay.card.y, lay.card.w, lay.card.h, self.ui_px(16.0) as f64, c.panel, Some(c.border));

        // status
        let st_px = self.font_px(10.0);
        let st_color = if self.status_is_error { c.error } else { c.muted };
        if !self.status_text.is_empty() {
            let st = self.status_text.clone();
            self.draw_text_aligned(hdc, &st, lay.status, st_px, 0, false, st_color, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }

        // display entry
        let e_px = self.font_px(Self::fit_pt(&self.display_text));
        if !self.display_text.is_empty() {
            let text = self.display_text.clone();
            let total_w = self.text_width(hdc, &text, e_px, 0, false);
            if total_w <= lay.entry.w {
                self.draw_text_aligned(hdc, &text, lay.entry, e_px, 0, false, c.text, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
            } else {
                let chars: Vec<char> = text.chars().collect();
                let mut start = chars.len();
                let mut w = 0;
                while start > 0 {
                    let ch: String = chars[start - 1].to_string();
                    let cwch = self.text_width(hdc, &ch, e_px, 0, false);
                    if w + cwch > lay.entry.w {
                        break;
                    }
                    w += cwch;
                    start -= 1;
                }
                let sub: String = chars[start..].iter().collect();
                self.draw_text_aligned(hdc, &sub, lay.entry, e_px, 0, false, c.text, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
            }
        }

        // buttons
        for (i, b) in BUTTONS.iter().enumerate() {
            let r = lay.buttons[i];
            let kc = match b.kind {
                BKind::Digit => c.digit,
                BKind::Op => c.op,
                BKind::Clear => c.clear,
                BKind::Accent => c.accent,
            };
            let pressed = self.press_btn == Some(i);
            let filled = if pressed { kc.press } else if self.hover_btn == Some(i) { kc.hover } else { kc.bg };
            let radius = 18.0_f64.min(r.w.min(r.h) as f64 * 0.26);
            Self::round_rect(hdc, r.x, r.y, r.w, r.h, radius, filled, None);
            let pt = if b.label == "=" {
                18.0
            } else if matches!(b.label, "√" | "x²" | "⌫" | "C") {
                14.0
            } else {
                15.0
            };
            let fpx = self.font_px(pt);
            let bold = b.label == "=";
            let face = if matches!(b.label, "√" | "⌫") { 1 } else { 0 };
            let tr = R { x: r.x, y: r.y + if pressed { self.ui_px(1.0) } else { 0 }, w: r.w, h: r.h };
            self.draw_text_aligned(hdc, b.label, tr, fpx, face, bold, kc.fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }

    fn hit_theme(&self, x: i32, y: i32) -> bool {
        unsafe {
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(self.hwnd, &mut rc);
            self.layout(rc.right, rc.bottom).theme.contains(x, y)
        }
    }

    fn hit_button(&self, x: i32, y: i32) -> Option<usize> {
        unsafe {
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(self.hwnd, &mut rc);
            let lay = self.layout(rc.right, rc.bottom);
            lay.buttons.iter().position(|b| b.contains(x, y))
        }
    }

    unsafe fn on_mouse_move(&mut self, x: i32, y: i32) {
        if !self.tracking {
            let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.hwnd, dwHoverTime: 0 };
            TrackMouseEvent(&mut tme);
            self.tracking = true;
        }
        if self.press_btn.is_none() && !self.press_theme {
            let ht = self.hit_theme(x, y);
            let hb = self.hit_button(x, y);
            if ht != self.hover_theme || hb != self.hover_btn {
                self.hover_theme = ht;
                self.hover_btn = hb;
                InvalidateRect(self.hwnd, std::ptr::null(), 0);
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[allow(dead_code)]
fn parse_hex_color(s: &str) -> Rgb {
    hex(s)
}

fn pick_icon_entry(data: &[u8], want: u8) -> Option<(usize, usize, u8, u8)> {
    if data.len() < 6 {
        return None;
    }
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    let mut best: Option<(usize, usize, u8, u8, i32)> = None;
    for i in 0..count {
        let off = 6 + i * 16;
        if off + 16 > data.len() {
            break;
        }
        let w = data[off];
        let h = data[off + 1];
        let size = u32::from_le_bytes([data[off + 8], data[off + 9], data[off + 10], data[off + 11]]) as usize;
        let offset = u32::from_le_bytes([data[off + 12], data[off + 13], data[off + 14], data[off + 15]]) as usize;
        let real_w = if w == 0 { 256 } else { w as i32 };
        let dist = (real_w - want as i32).abs();
        if offset + size <= data.len() && (best.is_none() || dist < best.unwrap().4) {
            best = Some((offset, size, w, h, dist));
        }
    }
    best.map(|b| (b.0, b.1, b.2, b.3))
}

unsafe fn create_icon(data: &[u8], want: u8) -> HICON {
    if let Some((off, size, w, h)) = pick_icon_entry(data, want) {
        let cx = if w == 0 { 256 } else { w as i32 };
        let cy = if h == 0 { 256 } else { h as i32 };
        let icon = CreateIconFromResourceEx(data.as_ptr().add(off), size as u32, 1, 0x00030000, cx, cy, 0);
        if !icon.is_null() {
            return icon;
        }
    }
    std::ptr::null_mut()
}

const ICON_BYTES: &[u8] = include_bytes!("../assets/icon.ico");
const WM_MOUSELEAVE_MSG: u32 = 0x02A3;

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = rc.right.max(1);
            let h = rc.bottom.max(1);
            let mem = CreateCompatibleDC(hdc);
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old = SelectObject(mem, bmp);
            if !APP.is_null() {
                app().paint(mem, w, h);
            }
            BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            EndPaint(hwnd, &ps);
            0
        }
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = lparam as *mut MINMAXINFO;
            if !APP.is_null() {
                let s = app().scale;
                let mut rc = RECT { left: 0, top: 0, right: (320.0 * s).round() as i32, bottom: (500.0 * s).round() as i32 };
                let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
                let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                AdjustWindowRectEx(&mut rc, style, 0, ex);
                (*mmi).ptMinTrackSize.x = rc.right - rc.left;
                (*mmi).ptMinTrackSize.y = rc.bottom - rc.top;
            }
            0
        }
        WM_MOUSEMOVE => {
            if !APP.is_null() {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                app().on_mouse_move(x, y);
            }
            0
        }
        WM_MOUSELEAVE_MSG => {
            if !APP.is_null() {
                let a = app();
                a.tracking = false;
                a.hover_btn = None;
                a.hover_theme = false;
                a.press_btn = None;
                a.press_theme = false;
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            if !APP.is_null() {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                SetCapture(hwnd);
                SetFocus(hwnd);
                let a = app();
                if a.hit_theme(x, y) {
                    a.press_theme = true;
                    a.press_btn = None;
                    a.hover_theme = true;
                } else if let Some(i) = a.hit_button(x, y) {
                    a.press_btn = Some(i);
                    a.press_theme = false;
                    a.hover_btn = Some(i);
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            if !APP.is_null() {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                ReleaseCapture();
                let a = app();
                if a.press_theme {
                    let inside = a.hit_theme(x, y);
                    a.press_theme = false;
                    a.hover_theme = inside;
                    if inside {
                        a.toggle_theme();
                    }
                }
                if let Some(pi) = a.press_btn {
                    let hb = a.hit_button(x, y);
                    a.press_btn = None;
                    a.hover_btn = hb;
                    if hb == Some(pi) {
                        let label = BUTTONS[pi].label;
                        a.press(label);
                    }
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_KEYDOWN => {
            if !APP.is_null() {
                let vk = wparam as u16;
                let ctrl = (GetKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
                let a = app();
                if ctrl {
                    if vk == 0x54 {
                        a.toggle_theme();
                    }
                    return 0;
                }
                match vk {
                    VK_RETURN => {
                        a.press("=");
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                        return 0;
                    }
                    VK_BACK => {
                        a.press("⌫");
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                        return 0;
                    }
                    VK_ESCAPE | VK_DELETE => {
                        a.press("C");
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                        return 0;
                    }
                    _ => {}
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CHAR => {
            if !APP.is_null() {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    let a = app();
                    if ch == '=' {
                        a.press("=");
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    } else if ch.is_ascii() && is_key_char(ch) {
                        let s = ch.to_string();
                        a.press(&s);
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                }
            }
            0
        }
        WM_DESTROY => {
            if !APP.is_null() {
                let a = app();
                for (_, f) in a.fonts.drain() {
                    if !f.is_null() {
                        DeleteObject(f);
                    }
                }
                if !a.big_icon.is_null() {
                    DestroyIcon(a.big_icon);
                    a.big_icon = std::ptr::null_mut();
                }
                if !a.small_icon.is_null() {
                    DestroyIcon(a.small_icon);
                    a.small_icon = std::ptr::null_mut();
                }
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
}

pub fn run() {
    unsafe {
        SetProcessDPIAware();
        let hinst: HINSTANCE = GetModuleHandleW(std::ptr::null());
        let class_name = wide("CalculatorRustWindow");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
        let style = WS_OVERLAPPEDWINDOW;
        let mut rc = RECT { left: 0, top: 0, right: 390, bottom: 600 };
        AdjustWindowRectEx(&mut rc, style, 0, WS_EX_APPWINDOW);
        let title = wide("Калькулятор");
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rc.right - rc.left,
            rc.bottom - rc.top,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        let big_icon = create_icon(ICON_BYTES, 32);
        let small_icon = create_icon(ICON_BYTES, 16);
        if !small_icon.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small_icon as LPARAM);
        }
        if !big_icon.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big_icon as LPARAM);
        }
        let screen = GetDC(std::ptr::null_mut());
        let dpi = GetDeviceCaps(screen, LOGPIXELSX as i32);
        ReleaseDC(std::ptr::null_mut(), screen);
        let scale = if dpi > 0 { dpi as f64 / 96.0 } else { 1.0 };
        let dark = load_theme();
        let mut calculator = Calculator::new();
        calculator.angle_mode = AngleMode::Rad;
        let a = Box::new(App {
            hwnd,
            theme_dark: dark,
            colors: build_colors(if dark { &DARK } else { &LIGHT }),
            calc: calculator,
            tokens: Vec::new(),
            just_evaluated: false,
            status_text: String::new(),
            status_is_error: false,
            display_text: String::new(),
            hover_btn: None,
            press_btn: None,
            hover_theme: false,
            press_theme: false,
            tracking: false,
            scale,
            fonts: HashMap::new(),
            big_icon,
            small_icon,
        });
        APP = Box::into_raw(a);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, APP as isize);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}