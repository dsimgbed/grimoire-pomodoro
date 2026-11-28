//! The host side: settings, saved state, drawing and taps.

use crate::timer::{Clock, Config, Phase, Press, Timer, STATE_LEN};

#[link(wasm_import_module = "grimoire")]
extern "C" {
    fn rect(x: i32, y: i32, w: i32, h: i32, style: i32);
    fn text(x: i32, y: i32, w: i32, h: i32, ptr: *const u8, len: usize, px: i32, center: i32);
    fn button(id: i32, x: i32, y: i32, w: i32, h: i32, ptr: *const u8, len: usize, style: i32);
    fn status(ptr: *const u8, len: usize);
    fn request_redraw(after_ms: i32);
    fn setting(key_ptr: *const u8, key_len: usize, out_ptr: *mut u8, out_cap: usize) -> i32;
    fn state_get(ptr: *mut u8, cap: usize) -> i32;
    fn state_set(ptr: *const u8, len: usize);
    fn now() -> i64;
}

const HIT_TOGGLE: i32 = 1;
const HIT_SKIP: i32 = 2;
const HIT_RESET: i32 = 3;

const STYLE_NORMAL: i32 = 0;
const STYLE_SELECTED: i32 = 1;

/// How far the resize grip reaches into the body from its bottom right corner, at 300 dpi.
const GRIP_REACH: i32 = 58;

fn with_setting<T>(key: &str, read: impl FnOnce(&str) -> Option<T>) -> Option<T> {
    let mut buf = [0u8; 16];
    let n = unsafe { setting(key.as_ptr(), key.len(), buf.as_mut_ptr(), buf.len()) };
    let value = buf.get(..usize::try_from(n).ok()?)?;
    read(core::str::from_utf8(value).ok()?)
}

fn number(key: &str) -> Option<i64> {
    with_setting(key, |v| v.parse().ok().filter(|n| (1..=24 * 60).contains(n)))
}

fn flag(key: &str, default: bool) -> bool {
    with_setting(key, |v| Some(v == "true")).unwrap_or(default)
}

fn config() -> Config {
    let d = Config::default();
    Config {
        focus: number("focus_minutes").map_or(d.focus, |m| m * 60),
        short_break: number("short_break_minutes").map_or(d.short_break, |m| m * 60),
        long_break: number("long_break_minutes").map_or(d.long_break, |m| m * 60),
        rounds: number("rounds").map_or(d.rounds, |n| n as u32),
        auto_start: flag("auto_start", d.auto_start),
    }
}

fn load() -> Timer {
    // one byte spare, so a longer state from another version is seen to be longer
    let mut buf = [0u8; STATE_LEN + 1];
    let n = unsafe { state_get(buf.as_mut_ptr(), buf.len()) };
    buf.get(..n.max(0) as usize).and_then(Timer::decode).unwrap_or_default()
}

fn save(t: &Timer) {
    let b = t.encode();
    unsafe { state_set(b.as_ptr(), b.len()) }
}

/// Loads the timer, brings it up to the present and saves it if that changed it.
fn current(cfg: &Config) -> (Timer, i64) {
    let mut t = load();
    let at = unsafe { now() };
    let before = t;
    t.advance(cfg, at);
    if t != before {
        save(&t);
    }
    (t, at)
}

fn label(x: i32, y: i32, w: i32, h: i32, s: &str, px: i32) {
    unsafe { text(x, y, w, h, s.as_ptr(), s.len(), px, 1) }
}

fn key(id: i32, x: i32, y: i32, w: i32, h: i32, s: &str, style: i32) {
    unsafe { button(id, x, y, w, h, s.as_ptr(), s.len(), style) }
}

#[no_mangle]
pub extern "C" fn widget_draw(width: i32, height: i32, scale_milli: i32) {
    let cfg = config();
    let (t, at) = current(&cfg);
    let left = t.left(&cfg, at);
    let length = t.length(&cfg).max(1);
    let seconds = with_setting("countdown", |v| Some(v == "seconds")).unwrap_or(false);

    let px = |v: i32| v * scale_milli / 1000;
    let gap = px(10);
    let button_h = (height / 5).clamp(px(56), px(100));
    // the title and the count; held by the width too, so "Take a long break" fits a tall, narrow frame
    let small = (height / 9).min(width / 11).clamp(px(34), px(52));

    // the phase, on a shaded band while a finished phase is waiting to be noticed
    let title = match (t.phase, t.alert) {
        (Phase::Focus, false) => "Focus",
        (Phase::ShortBreak, false) => "Short break",
        (Phase::LongBreak, false) => "Long break",
        (Phase::Focus, true) => "Break over: focus",
        (Phase::ShortBreak, true) => "Time for a break",
        (Phase::LongBreak, true) => "Take a long break",
    };
    let title_h = small + gap * 2;
    if t.alert {
        unsafe { rect(0, 0, width, title_h, STYLE_SELECTED) }
    }
    label(0, 0, width, title_h, title, small);

    // From the bottom up: count, buttons, progress bar; the time takes what is left. The count is
    // lowest because the frame's resize grip lies over the body's bottom right corner and takes
    // the taps there, so no button may reach into it.
    let count_h = px(GRIP_REACH).max(small + gap);
    let count_y = height - count_h;
    let buttons_y = count_y - gap - button_h;
    let bar_h = px(26);
    let bar_y = buttons_y - gap - bar_h;
    let time_h = (bar_y - title_h - gap).max(1);

    let time = if seconds {
        format!("{}:{:02}", left / 60, left % 60)
    } else {
        format!("{} min", (left + 59) / 60)
    };
    // sized by the width too, so "180:00" still fits a narrow frame
    let time_px = (time_h * 3 / 4).min(width / 4).clamp(1, 512);
    label(0, title_h, width, time_h, &time, time_px);

    unsafe { rect(0, bar_y, width, bar_h, STYLE_NORMAL) }
    let filled = (width as i64 * (length - left).clamp(0, length) / length) as i32;
    if filled >= bar_h {
        unsafe { rect(0, bar_y, filled, bar_h, STYLE_SELECTED) }
    }

    let toward_long = if t.phase == Phase::LongBreak { cfg.rounds } else { t.round.min(cfg.rounds) };
    let count = format!("Round {}/{} · Done {}", toward_long, cfg.rounds, t.done);
    // (kept clear of the grip on both sides, so it stays centered)
    let side_clear = px(GRIP_REACH);
    label(side_clear, count_y, width - side_clear * 2, count_h, &count, small);

    let main = match t.clock {
        Clock::Ready => "Start",
        Clock::Running { .. } => "Pause",
        Clock::Paused { .. } => "Resume",
    };
    let side = (width - gap * 2) * 3 / 10;
    let main_w = width - (side + gap) * 2;
    key(HIT_TOGGLE, 0, buttons_y, main_w, button_h, main, if t.running() { STYLE_SELECTED } else { STYLE_NORMAL });
    key(HIT_SKIP, main_w + gap, buttons_y, side, button_h, "Skip", STYLE_NORMAL);
    let reset = if t.reset_clears() { "Clear" } else { "Reset" };
    key(HIT_RESET, width - side, buttons_y, side, button_h, reset, STYLE_NORMAL);

    // draw again when the number on screen next changes
    if t.running() {
        let wait = if seconds { 1 } else { (left - 1).rem_euclid(60) + 1 };
        unsafe { request_redraw((wait * 1000) as i32) }
    }

    // for Grimoire's test scripts: phase|clock|seconds left|done
    let phase = match t.phase {
        Phase::Focus => "focus",
        Phase::ShortBreak => "short",
        Phase::LongBreak => "long",
    };
    let clock = match t.clock {
        Clock::Ready => "ready",
        Clock::Running { .. } => "running",
        Clock::Paused { .. } => "paused",
    };
    // (a running timer's seconds depend on when it was drawn, so they are left out)
    let shown = if t.running() { "-".to_string() } else { left.to_string() };
    let line = format!("{phase}|{clock}|{shown}|{}", t.done);
    unsafe { status(line.as_ptr(), line.len()) }
}

#[no_mangle]
pub extern "C" fn widget_tap(hit_id: i32) {
    let press = match hit_id {
        HIT_TOGGLE => Press::Toggle,
        HIT_SKIP => Press::Skip,
        HIT_RESET => Press::Reset,
        _ => Press::Elsewhere,
    };
    let mut t = load();
    t.press(&config(), unsafe { now() }, press);
    save(&t);
}
