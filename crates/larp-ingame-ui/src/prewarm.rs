use core::fmt::Write;

use larp_ui::primitives::Rect;
use larp_ui::theme::{Rgba, TypeToken, vd};
use larp_ui::views::Painter;

use crate::line::Line;

pub const COMPILING: &str = "COMPILING PIPELINES";
pub const LOADING: &str = "LOADING PIPELINES";
pub const FADE_S: f64 = 0.22;
pub const FILL_TAU_S: f64 = 0.12;
const FILL_SETTLE_S: f64 = 1.0;
const PULSE_S: f64 = 1.4;
const WARM: &str = "0123456789,/% ";

pub const HEADING: TypeToken = TypeToken { size: 24.0, line: 30.0, semibold: true };
pub const PERCENT: TypeToken = TypeToken { size: 14.0, line: 18.0, semibold: true };
pub const COUNT: TypeToken = TypeToken { size: 14.0, line: 18.0, semibold: false };
pub const PILL_TEXT: TypeToken = TypeToken { size: 12.0, line: 16.0, semibold: true };

pub const BAR_W: f32 = 540.0;
pub const BAR_H: f32 = 4.0;
pub const BAR_RADIUS: f32 = 2.0;
pub const SIDE_MARGIN: f32 = 48.0;
pub const HEADING_GAP: f32 = 15.0;
pub const READOUT_GAP: f32 = 11.0;
pub const BAR_CENTER_Y: f32 = 0.495;

pub const HEADING_INK: Rgba = Rgba::hex(0xFFFFFF).with_alpha(245);
pub const SHADOW: Rgba = Rgba::hex(0x000000).with_alpha(71);
pub const TRACK: Rgba = Rgba::hex(0xFFFFFF).with_alpha(46);
pub const FILL: Rgba = Rgba::hex(0xFFFFFF).with_alpha(240);
pub const PERCENT_INK: Rgba = Rgba::hex(0xFFFFFF).with_alpha(230);
pub const COUNT_INK: Rgba = Rgba::hex(0xFFFFFF).with_alpha(173);
pub const PULSE: Rgba = Rgba::hex(0xFFFFFF).with_alpha(200);
pub const PILL_PLATE: Rgba = Rgba::hex(0x101318).with_alpha(252);

pub const PILL_TOP: f32 = 6.0;
pub const PILL_H: f32 = 26.0;
const PILL_PAD: f32 = 12.0;
const PILL_GAP: f32 = 10.0;
const PILL_BAR_W: f32 = 120.0;
const PILL_BAR_H: f32 = 3.0;

// Imperio loading screen (added 2026-12-31).
/// Batches smaller than this keep the plain bar. The engine can report a
/// last "0 / 1" that never advances, which must not cover the game.
pub const SCENE_FROM: u64 = 10;
/// Measured time before a remaining time is shown.
const ETA_AFTER_S: f64 = 2.0;
pub const SCENE_PANEL_Y: f32 = 0.76;
const TIP_S: f64 = 8.0;
const TIPS: [&str; 5] = [
    "Fica tudo guardado: da próxima vez é mais rápido.",
    "No jogo, F9 mostra os FPS e a temperatura da placa.",
    "No jogo, F10 abre as definições sem saíres da partida.",
    "Fecha outros programas para isto acabar mais depressa.",
    "As luzes da cidade acendem à medida que o jogo fica pronto.",
];
const BRAND: &str = "IMPERIO OFICIAL";
const CREDIT: &str = "Motor Imperio";
const BRAND_TYPE: TypeToken = TypeToken { size: 108.0, line: 120.0, semibold: true };
const CREDIT_TYPE: TypeToken = TypeToken { size: 13.0, line: 17.0, semibold: false };
const SCENE_PERCENT: TypeToken = TypeToken { size: 38.0, line: 44.0, semibold: true };
const SCENE_TEXT: TypeToken = TypeToken { size: 16.0, line: 21.0, semibold: false };
const SCENE_WARM: &str = "Faltam cerca de min Falta menos de 1 min 0123456789";
const SKY: [Rgba; 3] = [Rgba::hex(0x150B33), Rgba::hex(0x6A1F78), Rgba::hex(0xFF7A6B)];
const SEA: [Rgba; 3] = [Rgba::hex(0x4A1560), Rgba::hex(0x230D45), Rgba::hex(0x0D0722)];
const SUN: [Rgba; 3] = [Rgba::hex(0xFFE08A), Rgba::hex(0xFF9A62), Rgba::hex(0xFF4F93)];
const SCENE_FILL: [Rgba; 3] = [Rgba::hex(0xFF4F93), Rgba::hex(0xFF7F72), Rgba::hex(0xFFC46B)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrewarmLook {
    Boot,
    Banner,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrewarmReport {
    pub made: u64,
    pub of: u64,
    pub loading_cache: bool,
    pub look: Option<PrewarmLook>,
}

impl PrewarmReport {
    pub const IDLE: PrewarmReport = PrewarmReport { made: 0, of: 0, loading_cache: false, look: None };

    pub fn active(made: u64, of: u64, loading_cache: bool, look: PrewarmLook) -> Self {
        Self { made, of, loading_cache, look: Some(look) }
    }
}

pub fn percent(made: u64, of: u64) -> Option<u8> {
    if of == 0 {
        return None;
    }
    if made >= of {
        return Some(100);
    }
    let rounded = (u128::from(made) * 100 + u128::from(of) / 2) / u128::from(of);
    Some(rounded.min(99) as u8)
}

pub fn fraction(made: u64, of: u64) -> f32 {
    if of == 0 { 0.0 } else { (made.min(of) as f64 / of as f64) as f32 }
}

pub fn grouped(n: u64) -> Line<32> {
    let mut digits = [0u8; 20];
    let mut len = 0;
    let mut rest = n;
    loop {
        digits[len] = b'0' + (rest % 10) as u8;
        len += 1;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    let mut out = Line::new();
    for i in (0..len).rev() {
        let _ = out.write_char(digits[i] as char);
        if i > 0 && i % 3 == 0 {
            let _ = out.write_char(',');
        }
    }
    out
}

pub fn count_line(made: u64, of: u64) -> Line<48> {
    if of == 0 {
        return Line::new();
    }
    let (made, of) = (grouped(made.min(of)), grouped(of));
    Line::format(format_args!("{} / {}", made.as_str(), of.as_str()))
}

pub fn percent_line(made: u64, of: u64) -> Line<8> {
    match percent(made, of) {
        Some(p) => Line::format(format_args!("{p}%")),
        None => Line::new(),
    }
}

pub fn upper(s: &str) -> Line<96> {
    let mut out = Line::new();
    for c in s.chars().flat_map(char::to_uppercase) {
        if out.write_char(c).is_err() {
            break;
        }
    }
    out
}

fn smoothstep(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[derive(Clone, Copy, Debug)]
pub struct Prewarm {
    latest: PrewarmReport,
    latched: PrewarmReport,
    level_from: f32,
    level_to: f32,
    level_at: f64,
    fill_from: f32,
    fill_to: f32,
    fill_at: f64,
    titles: [Line<96>; 2],
    batch_at: f64,
    batch_made: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct PrewarmView {
    pub t: f64,
    pub level: f32,
    pub look: PrewarmLook,
    pub made: u64,
    pub of: u64,
    pub fill: f32,
    pub title: Line<96>,
    /// Seconds left in this batch, once there is a rate to tell it from.
    pub left_s: Option<u64>,
    pub reduce_motion: bool,
}

impl Prewarm {
    pub fn new(t: f64) -> Self {
        Self {
            latest: PrewarmReport::IDLE,
            latched: PrewarmReport::IDLE,
            level_from: 0.0,
            level_to: 0.0,
            level_at: t,
            fill_from: 0.0,
            fill_to: 0.0,
            fill_at: t,
            titles: [upper(COMPILING), upper(LOADING)],
            batch_at: t,
            batch_made: 0,
        }
    }

    pub fn set_titles(&mut self, compiling: &str, loading: &str) {
        self.titles = [upper(compiling), upper(loading)];
    }

    pub fn latest(&self) -> PrewarmReport {
        self.latest
    }

    pub fn level(&self, t: f64) -> f32 {
        if self.level_from == self.level_to {
            return self.level_to;
        }
        let span = FADE_S * f64::from((self.level_to - self.level_from).abs());
        let k = smoothstep((t - self.level_at) / span.max(1e-6));
        self.level_from + (self.level_to - self.level_from) * k as f32
    }

    pub fn fill(&self, t: f64) -> f32 {
        let dt = t - self.fill_at;
        if self.fill_from == self.fill_to || dt >= FILL_SETTLE_S {
            return self.fill_to;
        }
        let k = (-dt.max(0.0) / FILL_TAU_S).exp() as f32;
        self.fill_to + (self.fill_from - self.fill_to) * k
    }

    fn fade(&mut self, target: f32, t: f64, instant: bool) {
        if instant {
            self.level_from = target;
            self.level_to = target;
            self.level_at = t;
        } else if self.level_to != target {
            self.level_from = self.level(t);
            self.level_to = target;
            self.level_at = t;
        }
    }

    fn snap_fill(&mut self, value: f32, t: f64) {
        self.fill_from = value;
        self.fill_to = value;
        self.fill_at = t;
    }

    pub fn set(&mut self, report: PrewarmReport, t: f64, instant: bool) {
        self.latest = report;
        let Some(look) = report.look else {
            self.fade(0.0, t, instant);
            return;
        };
        let level = self.level(t);
        let switching = self.latched.look != Some(look);
        if switching && level > 0.0 {
            self.fade(0.0, t, instant);
            if self.level(t) > 0.0 {
                return;
            }
        }
        let target = fraction(report.made, report.of);
        let fresh = switching || (self.level_to == 0.0 && self.level(t) == 0.0);
        if fresh || instant || report.of != self.latched.of || target < self.fill_to || report.made >= report.of {
            self.snap_fill(target, t);
        } else if target != self.fill_to {
            self.fill_from = self.fill(t);
            self.fill_to = target;
            self.fill_at = t;
        }
        if fresh
            || report.of < self.latched.of
            || report.made < self.latched.made
            || report.loading_cache != self.latched.loading_cache
        {
            self.batch_at = t;
            self.batch_made = report.made;
        }
        self.latched = report;
        self.fade(1.0, t, instant);
    }

    /// The time left at this batch's average rate.
    pub fn left_s(&self, t: f64) -> Option<u64> {
        let (spent, made) = (t - self.batch_at, self.latched.made.saturating_sub(self.batch_made));
        if spent < ETA_AFTER_S || made == 0 || self.latched.made >= self.latched.of {
            return None;
        }
        Some(((self.latched.of - self.latched.made) as f64 * spent / made as f64).ceil() as u64)
    }

    pub fn idle(&self, t: f64) -> bool {
        self.latest.look.is_none() && self.level_to == 0.0 && self.level(t) <= 0.0
    }

    pub fn view(&self, t: f64, reduce_motion: bool) -> Option<PrewarmView> {
        let level = self.level(t);
        let look = self.latched.look?;
        if level <= 0.0 {
            return None;
        }
        Some(PrewarmView {
            t,
            level,
            look,
            made: self.latched.made,
            of: self.latched.of,
            fill: self.fill(t),
            title: self.titles[usize::from(self.latched.loading_cache)],
            left_s: self.left_s(t),
            reduce_motion,
        })
    }
}

pub fn bar_width(full_w: f32) -> f32 {
    BAR_W.min(full_w - 2.0 * SIDE_MARGIN).max(1.0)
}

pub fn boot_bar(full_w: f32, full_h: f32) -> Rect {
    let w = bar_width(full_w);
    Rect::new((full_w - w) * 0.5, (full_h * BAR_CENTER_Y - BAR_H * 0.5).round(), w, BAR_H)
}

fn pulse(v: &PrewarmView, bar: Rect) -> Rect {
    let w = bar.w * 0.28;
    let phase = if v.reduce_motion { 0.5 } else { ((v.t / PULSE_S).fract()) as f32 };
    Rect::new(bar.x - w + (bar.w + w) * phase, bar.y, w, bar.h)
}

fn track_and_fill(p: &mut Painter, v: &PrewarmView, bar: Rect, radius: f32) {
    p.rect(bar, TRACK, radius);
    if v.of == 0 {
        let edge = PULSE.with_alpha(0);
        p.push_clip(bar);
        p.gradient(pulse(v, bar), [edge, PULSE, edge], 90.0, radius);
        p.pop_clip();
    } else {
        let w = (bar.w * v.fill.clamp(0.0, 1.0)).max(0.0);
        if w > 0.0 {
            p.rect(Rect::new(bar.x, bar.y, w, bar.h), FILL, radius.min(w * 0.5));
        }
    }
}

pub fn left_line(left_s: Option<u64>) -> Line<48> {
    match left_s {
        None => Line::new(),
        Some(s) if s < 60 => Line::format(format_args!("Falta menos de 1 min")),
        Some(s) => Line::format(format_args!("Faltam cerca de {} min", s.div_ceil(60))),
    }
}

/// A repeatable value in 0..1, so the scene is the same on every frame.
fn noise(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    ((x ^ (x >> 16)) & 0xFFFF) as f32 / 65_535.0
}

fn mix(a: Rgba, b: Rgba, k: f32) -> Rgba {
    let k = k.clamp(0.0, 1.0);
    let c = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * k).round() as u8;
    Rgba { r: c(a.r, b.r), g: c(a.g, b.g), b: c(a.b, b.b), a: c(a.a, b.a) }
}

fn ramp(stops: [Rgba; 3], k: f32) -> Rgba {
    if k < 0.5 { mix(stops[0], stops[1], k * 2.0) } else { mix(stops[1], stops[2], k * 2.0 - 1.0) }
}

fn disc(p: &mut Painter, x: f32, y: f32, r: f32, color: Rgba) {
    p.rect(Rect::new(x - r, y - r, r * 2.0, r * 2.0), color, r);
}

fn stars(p: &mut Painter, t: f32, fw: f32, horizon: f32) {
    for i in 0..110u32 {
        let (x, y) = (noise(i * 3 + 1) * fw, noise(i * 3 + 2).powf(1.6) * horizon * 0.55);
        let twinkle = 0.6 + 0.4 * (t * (0.7 + noise(i) * 1.6) + noise(i * 7) * 6.3).sin();
        let size = 1.2 + noise(i * 5 + 4) * 1.8;
        let a = 190.0 * twinkle * (1.0 - y / (horizon * 0.6));
        disc(p, x, y, size * 0.5 + 0.3, Rgba::hex(0xFFF1E0).with_alpha(a as u8));
    }
}

fn clouds(p: &mut Painter, t: f32, fw: f32, horizon: f32) {
    for i in 0..9u32 {
        let w = 220.0 + noise(i + 400) * 380.0;
        let span = fw + w;
        let x = (noise(i + 420) * span + t * (3.0 + noise(i + 440) * 5.0)) % span - w;
        let y = horizon * (0.34 + 0.44 * noise(i + 460));
        let tone = Rgba::hex(0xFFB08A);
        let edge = tone.with_alpha(0);
        for (k, (shrink, a)) in [(1.0, 46), (0.66, 40), (0.4, 34)].into_iter().enumerate() {
            let lw = w * shrink;
            let r = Rect::new(x + (w - lw) * 0.5, y - k as f32 * 6.0, lw, 7.0);
            p.gradient(r, [edge, tone.with_alpha(a), edge], 90.0, 3.5);
        }
    }
}

fn sun(p: &mut Painter, cx: f32, cy: f32, r: f32, horizon: f32, t: f32) {
    let breathe = 1.0 + 0.015 * (t * 0.9).sin();
    for i in 0..44 {
        disc(p, cx, cy, r * (2.3 - i as f32 * 0.0295) * breathe, Rgba::hex(0xFF8A70).with_alpha(if i < 22 { 2 } else { 4 }));
    }
    p.gradient(Rect::new(cx - r, cy - r, r * 2.0, r * 2.0), SUN, 180.0, r);
    // The dark bands of a retro sunset, cut in the colour of the sky behind them.
    for i in 0..7 {
        let k = i as f32;
        let y = cy + r * (0.10 + k * 0.125);
        let sky = ramp(SKY, y / horizon);
        let half = (r * r - (y - cy) * (y - cy)).max(0.0).sqrt() + 1.0;
        p.rect(Rect::new(cx - half, y, half * 2.0, 3.0 + k * 1.9), mix(sky, Rgba::hex(0xFF6F8A), 0.28), 0.0);
    }
}

struct City {
    seed: u32,
    low: f32,
    high: f32,
    wall: Rgba,
    windows: bool,
}

/// A row of buildings, lower around the sun. `lit` of its windows are on.
fn city(p: &mut Painter, c: &City, fw: f32, base: f32, lit: f32, t: f32) {
    let (mut x, mut i) = (-20.0_f32, c.seed);
    while x < fw {
        let w = (34.0 + noise(i) * 62.0).round();
        let side = (((x + w * 0.5) / fw - 0.5).abs() * 2.0).powf(1.25);
        let h = ((c.low + (c.high - c.low) * side) * (0.5 + 0.5 * noise(i + 1))).round();
        let top = base - h;
        p.rect(Rect::new(x, top, w + 1.0, h), c.wall, 0.0);
        let style = noise(i + 2);
        if style > 0.72 && h > 60.0 {
            p.rect(Rect::new(x + w * 0.25, top - 12.0, w * 0.5, 13.0), c.wall, 0.0);
            p.rect(Rect::new(x + w * 0.5 - 1.0, top - 40.0, 2.0, 30.0), c.wall, 0.0);
            if c.windows {
                let blink = (0.5 + 0.5 * (t * 2.4 + noise(i + 3) * 6.3).sin()).powi(3);
                disc(p, x + w * 0.5, top - 41.0, 2.4, Rgba::hex(0xFF4060).with_alpha(60 + (190.0 * blink) as u8));
            }
        } else if style < 0.22 {
            p.rect(Rect::new(x + 5.0, top - 7.0, w - 10.0, 8.0), c.wall, 0.0);
        }
        if c.windows {
            let (cols, rows) = (((w - 10.0) / 10.0) as u32, ((h - 12.0) / 13.0).max(0.0) as u32);
            for row in 0..rows {
                for col in 0..cols {
                    let n = i.wrapping_mul(131).wrapping_add(row * 17 + col * 5 + 9_000);
                    if noise(n) > 0.62 {
                        continue;
                    }
                    let on = ((lit * 1.08 - noise(n + 1)) * 14.0).clamp(0.0, 1.0);
                    let tone = if noise(n + 2) > 0.8 { Rgba::hex(0xFF7FB0) } else { Rgba::hex(0xFFD58A) };
                    let a = 20.0 + on * (150.0 + 70.0 * noise(n + 3));
                    p.rect(Rect::new(x + 7.0 + col as f32 * 10.0, top + 9.0 + row as f32 * 13.0, 5.0, 7.0), tone.with_alpha(a as u8), 0.0);
                }
            }
        }
        x += w + if noise(i + 4) > 0.8 { 8.0 } else { 0.0 };
        i += 11;
    }
}

fn sea(p: &mut Painter, t: f32, cx: f32, fw: f32, fh: f32, horizon: f32, r: f32, lit: f32) {
    p.gradient(Rect::new(0.0, horizon, fw, fh - horizon), SEA, 180.0, 0.0);
    let glow = Rgba::hex(0xFF8F78);
    p.gradient(Rect::new(0.0, horizon, fw, 2.0), [glow.with_alpha(40), glow.with_alpha(230), glow.with_alpha(40)], 90.0, 0.0);
    for i in 0..24u32 {
        let k = i as f32 / 23.0;
        let y = horizon + 6.0 + 200.0 * k.powf(1.25);
        let w = r * (1.75 - 1.15 * k) * (0.72 + 0.28 * (t * 1.1 + i as f32 * 1.9).sin());
        let x = cx + (t * 0.8 + i as f32 * 1.3).sin() * (4.0 + 12.0 * k);
        let tone = ramp(SUN, k).with_alpha((175.0 * (1.0 - k) + 12.0) as u8);
        p.gradient(Rect::new(x - w * 0.5, y, w, 2.5 + 2.0 * k), [tone.with_alpha(0), tone, tone.with_alpha(0)], 90.0, 1.2);
    }
    for i in 0..90u32 {
        let k = noise(i + 700);
        let y = horizon + 8.0 + k * k * 240.0;
        let a = (0.5 + 0.5 * (t * (0.8 + noise(i + 720)) + noise(i + 740) * 6.3).sin()) * (1.0 - k) * (40.0 + 110.0 * lit);
        let tone = if noise(i + 760) > 0.5 { Rgba::hex(0xFF8FB8) } else { Rgba::hex(0xFFC98A) };
        p.rect(Rect::new(noise(i + 780) * fw, y, 10.0 + 34.0 * k, 1.6), tone.with_alpha(a as u8), 0.8);
    }
}

/// `flip` is 1 or -1: the side the trunk leans to.
fn palm(p: &mut Painter, foot: [f32; 2], height: f32, flip: f32, seed: u32, t: f32) {
    let ink = Rgba::hex(0x12061F);
    let sway = (t * 0.7 + seed as f32).sin();
    let at = |k: f32| [foot[0] + flip * height * (0.05 * k + 0.17 * k * k) + sway * height * 0.008 * k * k, foot[1] - height * k];
    for i in 0..16 {
        let k = i as f32 / 16.0;
        p.segment(at(k), at(k + 0.07), height * (0.040 - 0.018 * k), ink);
    }
    let crown = at(1.0);
    for f in 0..10u32 {
        let spread = f as f32 / 9.0;
        let angle = (-205.0 + 230.0 * spread + (noise(seed + f) - 0.5) * 16.0 + sway * 1.6).to_radians();
        let long = height * (0.34 + 0.12 * noise(seed + f + 30));
        let drop = height * (0.20 + 0.10 * noise(seed + f + 60));
        let rib = |k: f32| [crown[0] + angle.cos() * long * k, crown[1] + angle.sin() * long * k * 0.8 + drop * k * k];
        for i in 0..9 {
            let k = i as f32 / 9.0;
            p.segment(rib(k), rib(k + 0.12), height * (0.011 - 0.007 * k), ink);
        }
        for i in 2..26 {
            let k = i as f32 / 26.0;
            let (a, b) = (rib(k), rib(k + 0.03));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let n = (dx * dx + dy * dy).sqrt().max(0.01);
            let (dx, dy) = (dx / n, dy / n);
            let leaf = height * 0.105 * (k * 3.0).min(1.0) * (1.15 - 0.75 * k);
            for side in [-1.0_f32, 1.0] {
                let tip = [a[0] + leaf * (dx * 0.75 - dy * side * 0.55), a[1] + leaf * (dy * 0.75 + dx * side * 0.55 + 0.42)];
                p.segment(a, tip, height * 0.0062, ink);
            }
        }
    }
    for (dx, dy) in [(-0.016, 0.012), (0.014, 0.016), (0.0, 0.026)] {
        disc(p, crown[0] + dx * height, crown[1] + dy * height, height * 0.016, ink);
    }
}

fn brand(p: &mut Painter, cx: f32, y: f32, size: TypeToken) {
    for (d, a) in [(9.0, 60), (7.0, 90), (5.0, 130)] {
        p.text_center(BRAND, cx + d, y + d, size, Rgba::hex(0x2A0A3C).with_alpha(a));
    }
    p.text_center(BRAND, cx + 4.0, y + 4.0, size, Rgba::hex(0xFF2F86));
    p.text_center(BRAND, cx + 2.0, y + 2.0, size, Rgba::hex(0xC2186B));
    p.text_center(BRAND, cx, y, size, Rgba::hex(0xFFF6EC));
}

/// "21 567 de 104 744", the way Portuguese groups digits.
pub fn scene_count(made: u64, of: u64) -> Line<48> {
    let mut out = Line::new();
    for (i, n) in [made.min(of), of].into_iter().enumerate() {
        if i > 0 {
            let _ = out.write_str(" de ");
        }
        for c in grouped(n).as_str().chars() {
            let _ = out.write_char(if c == ',' { ' ' } else { c });
        }
    }
    out
}

pub fn scene_tip(t: f64) -> &'static str {
    TIPS[(t.max(0.0) / TIP_S) as usize % TIPS.len()]
}

pub fn scene_panel(full_w: f32, full_h: f32) -> Rect {
    let w = 900.0_f32.min(full_w - 2.0 * SIDE_MARGIN).max(1.0);
    Rect::new((full_w - w) * 0.5, (full_h * SCENE_PANEL_Y).round(), w, 128.0)
}

pub fn scene_bar(full_w: f32, full_h: f32) -> Rect {
    let r = scene_panel(full_w, full_h);
    Rect::new(r.x + 30.0, r.y + 64.0, (r.w - 60.0).max(1.0), 14.0)
}

fn progress(p: &mut Painter, v: &PrewarmView, t: f32, fw: f32, fh: f32) {
    let (panel, bar) = (scene_panel(fw, fh), scene_bar(fw, fh));
    p.rect(panel, Rgba::hex(0x16072A).with_alpha(205), 24.0);
    p.border(panel, Rgba::hex(0xFF5C93).with_alpha(120), 1.5, 24.0, None);
    let head = bar.y - 18.0;
    p.text(v.title.as_str(), bar.x, head, HEADING, HEADING_INK, false);
    p.text_right(percent_line(v.made, v.of).as_str(), bar.right(), head + 2.0, SCENE_PERCENT, Rgba::hex(0xFFC46B), true);
    let radius = bar.h * 0.5;
    p.rect(bar, Rgba::hex(0xFFFFFF).with_alpha(34), radius);
    let w = bar.w * v.fill.clamp(0.0, 1.0);
    if w >= 1.0 {
        let fill = Rect::new(bar.x, bar.y, w, bar.h);
        p.gradient(fill, SCENE_FILL, 90.0, radius.min(w * 0.5));
        if w > bar.h {
            let shine = Rgba::hex(0xFFFFFF);
            let span = w + 180.0;
            let x = bar.x - 180.0 + (t / 2.6).fract() * span;
            p.push_clip(Rect::new(fill.x + radius * 0.5, fill.y, (w - radius).max(1.0), fill.h));
            p.gradient(Rect::new(x, bar.y, 180.0, bar.h), [shine.with_alpha(0), shine.with_alpha(105), shine.with_alpha(0)], 90.0, 0.0);
            p.pop_clip();
            let (hx, hy) = (fill.right() - radius, bar.y + radius);
            for (r, a) in [(20.0, 22), (15.0, 36), (11.0, 60)] {
                disc(p, hx, hy, r + 1.5 * (t * 3.0).sin(), Rgba::hex(0xFFC46B).with_alpha(a));
            }
            disc(p, hx, hy, radius - 1.0, Rgba::hex(0xFFF6EC));
        }
    }
    let foot = bar.bottom() + 28.0;
    p.text(left_line(v.left_s).as_str(), bar.x, foot, SCENE_TEXT, PERCENT_INK, false);
    p.text_right(scene_count(v.made, v.of).as_str(), bar.right(), foot, SCENE_TEXT, COUNT_INK, true);
    // Each tip fades in and out on its own clock.
    let k = (v.t.max(0.0) / TIP_S).fract() as f32 * TIP_S as f32;
    let seen = if v.reduce_motion { 1.0 } else { (k / 0.5).min((TIP_S as f32 - k) / 0.5).clamp(0.0, 1.0) };
    let ink = Rgba::hex(0xFFE3EE).with_alpha((225.0 * seen) as u8);
    p.text_center(scene_tip(v.t), fw * 0.5, panel.bottom() + 36.0, SCENE_TEXT, ink);
}

fn paint_scene(p: &mut Painter, v: &PrewarmView) {
    p.measure(WARM, HEADING, true);
    p.measure(WARM, SCENE_PERCENT, true);
    p.measure(WARM, SCENE_TEXT, true);
    p.measure(SCENE_WARM, SCENE_TEXT, false);
    for tip in TIPS {
        p.measure(tip, SCENE_TEXT, false);
    }
    let (fw, fh) = (p.full_w(), p.full_h());
    let cx = fw * 0.5;
    let horizon = (fh * 0.62).round();
    // An hour is enough: f32 keeps the motion smooth below it.
    let t = if v.reduce_motion { 2.0 } else { (v.t % 3_600.0) as f32 };
    let lit = v.fill.clamp(0.0, 1.0);
    p.set_opacity(v.level);
    p.gradient(Rect::new(0.0, 0.0, fw, horizon + 1.0), SKY, 180.0, 0.0);
    stars(p, t, fw, horizon);
    let r = 255.0_f32.min(fw * 0.3);
    p.push_clip(Rect::new(0.0, 0.0, fw, horizon));
    sun(p, cx, horizon - r * 0.72, r, horizon, t);
    clouds(p, t, fw, horizon);
    city(p, &City { seed: 31, low: 46.0, high: 250.0, wall: Rgba::hex(0x8A3A78), windows: false }, fw, horizon, lit, t);
    city(p, &City { seed: 977, low: 26.0, high: 190.0, wall: Rgba::hex(0x35104A), windows: true }, fw, horizon, lit, t);
    p.pop_clip();
    sea(p, t, cx, fw, fh, horizon, r, lit);
    if fw >= 1_300.0 {
        let tall = fh.min(fw * 0.5625);
        for (edge, flip) in [(0.0, 1.0_f32), (fw, -1.0)] {
            let x = |d: f32| edge + flip * d;
            let sand = Rgba::hex(0x12061F);
            disc(p, x(40.0), fh + 760.0, 850.0, sand);
            disc(p, x(-60.0), fh + 330.0, 480.0, sand);
            palm(p, [x(70.0), fh - 60.0], tall * 0.60, flip, 5 + edge as u32, t);
            palm(p, [x(200.0), fh - 40.0], tall * 0.36, flip, 19 + edge as u32, t);
        }
    }
    let size = if fw >= 1_000.0 { BRAND_TYPE } else { TypeToken { size: 46.0, line: 52.0, semibold: true } };
    brand(p, cx, horizon - r * 0.72 + size.size * 0.18, size);
    progress(p, v, t, fw, fh);
    p.text_center(CREDIT, cx, fh - 24.0, CREDIT_TYPE, COUNT_INK);
    p.set_opacity(1.0);
}

pub fn paint_boot(p: &mut Painter, v: &PrewarmView) {
    let (fw, fh) = (p.full_w(), p.full_h());
    if v.of >= SCENE_FROM {
        paint_scene(p, v);
        return;
    }
    p.measure(WARM, PERCENT, true);
    p.measure(WARM, COUNT, true);
    p.set_opacity(v.level);
    let bar = boot_bar(fw, fh);
    let cx = fw * 0.5;
    let heading = v.title.as_str();
    let baseline = bar.y - HEADING_GAP;
    p.text_center(heading, cx + 1.0, baseline + 1.0, HEADING, SHADOW);
    p.text_center(heading, cx, baseline, HEADING, HEADING_INK);
    track_and_fill(p, v, bar, BAR_RADIUS);
    if v.of > 0 {
        let readout = bar.bottom() + READOUT_GAP + PERCENT.size * 0.72;
        let pct = percent_line(v.made, v.of);
        let count = count_line(v.made, v.of);
        p.text(pct.as_str(), bar.x, readout, PERCENT, PERCENT_INK, true);
        p.text_right(count.as_str(), bar.right(), readout, COUNT, COUNT_INK, true);
    }
    p.set_opacity(1.0);
}

pub fn pill_rect(p: &mut Painter, v: &PrewarmView) -> Rect {
    let title = p.measure(v.title.as_str(), PILL_TEXT, false);
    let pct = p.measure("100%", PILL_TEXT, true);
    let w = (PILL_PAD * 2.0 + title + PILL_GAP + PILL_BAR_W + PILL_GAP + pct).min(p.full_w() - 2.0 * PILL_PAD);
    Rect::new((p.full_w() - w) * 0.5, PILL_TOP, w, PILL_H)
}

pub fn paint_banner(p: &mut Painter, v: &PrewarmView) {
    p.measure(WARM, PILL_TEXT, true);
    let r = pill_rect(p, v);
    p.set_opacity(v.level);
    p.rect(r, PILL_PLATE, r.h * 0.5);
    p.border(r, vd::BORDER_CONTROL, 1.0, r.h * 0.5, None);
    p.push_clip(r);
    let baseline = r.y + r.h * 0.5 + PILL_TEXT.size * 0.36;
    let x = r.x + PILL_PAD;
    let title_w = p.text(v.title.as_str(), x, baseline, PILL_TEXT, HEADING_INK, false);
    let bar = Rect::new(x + title_w + PILL_GAP, (r.y + (r.h - PILL_BAR_H) * 0.5).round(), PILL_BAR_W, PILL_BAR_H);
    track_and_fill(p, v, bar, PILL_BAR_H * 0.5);
    let pct = percent_line(v.made, v.of);
    p.text(pct.as_str(), bar.right() + PILL_GAP, baseline, PILL_TEXT, PERCENT_INK, true);
    p.pop_clip();
    p.set_opacity(1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentages_round_to_nearest_and_never_claim_done_early() {
        assert_eq!(percent(58_565, 60_620), Some(97));
        assert_eq!(percent(25_460, 60_620), Some(42));
        assert_eq!(percent(60_619, 60_620), Some(99));
        assert_eq!(percent(60_620, 60_620), Some(100));
        assert_eq!(percent(70_000, 60_620), Some(100));
        assert_eq!(percent(0, 60_620), Some(0));
        assert_eq!(percent(0, 0), None);
        assert_eq!(percent(u64::MAX - 1, u64::MAX), Some(99));
        assert_eq!(fraction(5, 0), 0.0);
        assert_eq!(fraction(9, 3), 1.0);
    }

    #[test]
    fn counts_are_grouped_by_thousands_in_a_fixed_buffer() {
        assert_eq!(grouped(0).as_str(), "0");
        assert_eq!(grouped(999).as_str(), "999");
        assert_eq!(grouped(1_000).as_str(), "1,000");
        assert_eq!(grouped(58_565).as_str(), "58,565");
        assert_eq!(grouped(1_234_567).as_str(), "1,234,567");
        assert_eq!(grouped(u64::MAX).as_str(), "18,446,744,073,709,551,615");
        assert_eq!(count_line(58_565, 60_620).as_str(), "58,565 / 60,620");
        assert_eq!(count_line(70_000, 60_620).as_str(), "60,620 / 60,620");
        assert_eq!(percent_line(58_565, 60_620).as_str(), "97%");
        assert_eq!(count_line(0, 0).as_str(), "");
        assert_eq!(percent_line(0, 0).as_str(), "");
    }

    #[test]
    fn the_scene_counts_in_portuguese_and_turns_its_tips() {
        assert_eq!(scene_count(21_567, 104_744).as_str(), "21 567 de 104 744");
        assert_eq!(scene_count(900, 800).as_str(), "800 de 800");
        assert_eq!(scene_tip(-1.0), TIPS[0]);
        assert_eq!(scene_tip(TIP_S * 1.5), TIPS[1]);
        assert_eq!(scene_tip(TIP_S * TIPS.len() as f64 + 0.1), TIPS[0]);
    }

    #[test]
    fn headings_are_uppercased_without_allocating_and_keep_their_translation() {
        assert_eq!(upper("Compiling pipelines").as_str(), "COMPILING PIPELINES");
        assert_eq!(upper("Компиляция шейдеров").as_str(), "КОМПИЛЯЦИЯ ШЕЙДЕРОВ");
        assert_eq!(upper("Kompilacja shaderów").as_str(), "KOMPILACJA SHADERÓW");
        let p = Prewarm::new(0.0);
        assert_eq!(p.titles[0].as_str(), COMPILING);
        assert_eq!(p.titles[1].as_str(), LOADING);
    }

    fn boot(made: u64, of: u64) -> PrewarmReport {
        PrewarmReport::active(made, of, false, PrewarmLook::Boot)
    }

    #[test]
    fn the_screen_fades_in_and_out_over_220_ms_and_then_rests_idle() {
        let mut p = Prewarm::new(0.0);
        assert!(p.idle(0.0) && p.view(0.0, false).is_none());
        p.set(boot(100, 1_000), 1.0, false);
        assert!(!p.idle(1.0));
        let mid = p.level(1.0 + FADE_S * 0.5);
        assert!(mid > 0.2 && mid < 0.8, "{mid}");
        assert_eq!(p.level(1.0 + FADE_S + 1e-3), 1.0);
        p.set(PrewarmReport::IDLE, 2.0, false);
        assert!(!p.idle(2.0 + FADE_S * 0.5));
        let fading = p.view(2.0 + FADE_S * 0.5, false).expect("still fading");
        assert_eq!((fading.made, fading.of, fading.look), (100, 1_000, PrewarmLook::Boot), "the fade keeps the last layout");
        assert!(p.idle(2.0 + FADE_S + 1e-3));
        assert!(p.view(2.0 + FADE_S + 1e-3, false).is_none());
    }

    #[test]
    fn reduce_motion_snaps_both_the_fade_and_the_fill() {
        let mut p = Prewarm::new(0.0);
        p.set(boot(100, 1_000), 1.0, true);
        assert_eq!(p.level(1.0), 1.0);
        p.set(boot(900, 1_000), 1.1, true);
        assert_eq!(p.fill(1.1), 0.9);
        p.set(PrewarmReport::IDLE, 1.2, true);
        assert!(p.idle(1.2));
    }

    #[test]
    fn the_fill_eases_toward_progress_and_snaps_when_done_or_restarted() {
        let mut p = Prewarm::new(0.0);
        p.set(boot(0, 1_000), 0.0, false);
        assert_eq!(p.fill(0.0), 0.0);
        p.set(boot(500, 1_000), 1.0, false);
        let eased = p.fill(1.0 + FILL_TAU_S);
        assert!(eased > 0.25 && eased < 0.45, "{eased}");
        assert_eq!(p.fill(3.0), 0.5);
        p.set(boot(1_000, 1_000), 3.0, false);
        assert_eq!(p.fill(3.0), 1.0, "made == of fills at once");
        p.set(boot(10, 2_000), 4.0, false);
        assert_eq!(p.fill(4.0), 0.005, "a new batch restarts the bar");
    }

    #[test]
    fn a_look_change_fades_the_boot_screen_out_before_the_banner_comes_in() {
        let mut p = Prewarm::new(0.0);
        p.set(boot(10, 100), 0.0, true);
        p.set(PrewarmReport::active(50, 100, false, PrewarmLook::Banner), 1.0, false);
        let v = p.view(1.0 + FADE_S * 0.5, false).expect("fading boot screen");
        assert_eq!(v.look, PrewarmLook::Boot);
        p.set(PrewarmReport::active(50, 100, false, PrewarmLook::Banner), 1.0 + FADE_S + 1e-3, false);
        p.set(PrewarmReport::active(50, 100, false, PrewarmLook::Banner), 1.0 + 3.0 * FADE_S, false);
        let v = p.view(1.0 + 3.0 * FADE_S, false).expect("banner");
        assert_eq!(v.look, PrewarmLook::Banner);
        assert_eq!(v.level, 1.0);
    }

    #[test]
    fn the_remaining_time_waits_for_a_rate_and_starts_over_with_each_batch() {
        let mut p = Prewarm::new(0.0);
        p.set(boot(1_000, 7_000), 0.0, true);
        assert_eq!(p.left_s(1.0), None);
        p.set(boot(2_000, 7_000), 10.0, true);
        assert_eq!(p.left_s(10.0), Some(50));
        p.set(boot(0, 500), 11.0, true);
        assert_eq!(p.left_s(20.0), None, "nothing made in the new batch yet");
        p.set(boot(500, 500), 30.0, true);
        assert_eq!(p.left_s(30.0), None);
        assert_eq!(left_line(None).as_str(), "");
        assert_eq!(left_line(Some(50)).as_str(), "Falta menos de 1 min");
        assert_eq!(left_line(Some(61)).as_str(), "Faltam cerca de 2 min");
    }

    #[test]
    fn the_bar_stays_on_screen_on_narrow_and_ultrawide_outputs() {
        for (w, h) in [(1920.0, 1080.0), (2560.0 * 1080.0 / 1440.0, 1080.0), (3440.0 * 1080.0 / 1440.0, 1080.0), (480.0, 1080.0)] {
            let bar = boot_bar(w, h);
            assert!(bar.x >= SIDE_MARGIN - 0.01 && bar.right() <= w - SIDE_MARGIN + 0.01, "{w}: {bar:?}");
            assert!((bar.x + bar.w * 0.5 - w * 0.5).abs() < 0.01);
            assert!(bar.w <= BAR_W);
        }
    }
}
