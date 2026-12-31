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
pub const SCENE_BAR_Y: f32 = 0.80;
const BRAND: &str = "VICE IMPERIO";
const CREDIT: &str = "Motor Imperio, baseado em Larp More Better (GPL-3.0)";
const BRAND_TYPE: TypeToken = TypeToken { size: 104.0, line: 116.0, semibold: true };
const CREDIT_TYPE: TypeToken = TypeToken { size: 13.0, line: 17.0, semibold: false };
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

pub fn scene_bar(full_w: f32, full_h: f32) -> Rect {
    let w = 760.0_f32.min(full_w - 2.0 * SIDE_MARGIN).max(1.0);
    Rect::new((full_w - w) * 0.5, (full_h * SCENE_BAR_Y).round(), w, 10.0)
}

fn paint_scene(p: &mut Painter, v: &PrewarmView) {
    let (fw, fh) = (p.full_w(), p.full_h());
    let cx = fw * 0.5;
    let horizon = (fh * 0.62).round();
    p.set_opacity(v.level);
    p.gradient(Rect::new(0.0, 0.0, fw, horizon + 1.0), SKY, 180.0, 0.0);
    let sun = 460.0_f32.min(fw * 0.6);
    p.push_clip(Rect::new(0.0, 0.0, fw, horizon));
    p.gradient(Rect::new(cx - sun * 0.5, horizon - sun * 0.78, sun, sun), SUN, 180.0, sun * 0.5);
    p.pop_clip();
    p.gradient(Rect::new(0.0, horizon, fw, fh - horizon), SEA, 180.0, 0.0);
    for i in 0..7 {
        let k = i as f32;
        let w = sun * (0.86 - k * 0.1);
        let line = Rect::new(cx - w * 0.5, horizon + 8.0 + k * 13.0, w, 3.0);
        p.rect(line, Rgba::hex(0xFF8A70).with_alpha(150 - i * 18), 1.5);
    }
    let brand = BRAND_TYPE;
    let baseline = horizon - 96.0;
    p.text_center(BRAND, cx + 3.0, baseline + 4.0, brand, Rgba::hex(0x1A0B33).with_alpha(190));
    p.text_center(BRAND, cx, baseline, brand, Rgba::hex(0xFFFFFF));
    let bar = scene_bar(fw, fh);
    p.text_center(v.title.as_str(), cx, bar.y - 20.0, HEADING, HEADING_INK);
    p.rect(bar, TRACK, 5.0);
    let w = bar.w * v.fill.clamp(0.0, 1.0);
    if w >= 1.0 {
        p.gradient(Rect::new(bar.x, bar.y, w, bar.h), SCENE_FILL, 90.0, 5.0_f32.min(w * 0.5));
    }
    let readout = bar.bottom() + 26.0;
    p.text(percent_line(v.made, v.of).as_str(), bar.x, readout, HEADING, HEADING_INK, true);
    p.text_right(count_line(v.made, v.of).as_str(), bar.right(), readout, COUNT, COUNT_INK, true);
    p.text_center(left_line(v.left_s).as_str(), cx, readout, COUNT, PERCENT_INK);
    p.text_center(CREDIT, cx, fh - 28.0, CREDIT_TYPE, COUNT_INK);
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
