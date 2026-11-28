//! The timer itself: no drawing and no host calls, so it is tested on any machine.
//!
//! Time is the host's wall clock in whole seconds. A running phase is stored as the moment it ends,
//! not as a count that ticks down, so it stays right while the frame is minimized or closed.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// phase lengths in seconds
    pub focus: i64,
    pub short_break: i64,
    pub long_break: i64,
    /// focus sessions before a long break
    pub rounds: u32,
    pub auto_start: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { focus: 25 * 60, short_break: 5 * 60, long_break: 15 * 60, rounds: 4, auto_start: false }
    }
}

impl Config {
    pub fn length(&self, phase: Phase) -> i64 {
        match phase {
            Phase::Focus => self.focus,
            Phase::ShortBreak => self.short_break,
            Phase::LongBreak => self.long_break,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    /// not started: the phase has its full length, whatever the settings now say that is
    Ready,
    Running { end: i64, length: i64 },
    Paused { left: i64, length: i64 },
}

/// What a tap landed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Toggle,
    Skip,
    Reset,
    /// the body, beside the buttons
    Elsewhere,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timer {
    pub phase: Phase,
    pub clock: Clock,
    /// focus sessions run to the end since the last clear
    pub done: u32,
    /// of those, the ones counted toward the next long break
    pub round: u32,
    /// a phase ran out and nobody has touched the timer since
    pub alert: bool,
}

impl Default for Timer {
    fn default() -> Self {
        Timer { phase: Phase::Focus, clock: Clock::Ready, done: 0, round: 0, alert: false }
    }
}

impl Timer {
    pub fn running(&self) -> bool {
        matches!(self.clock, Clock::Running { .. })
    }

    /// Seconds left in the current phase.
    pub fn left(&self, cfg: &Config, now: i64) -> i64 {
        match self.clock {
            Clock::Ready => cfg.length(self.phase),
            Clock::Running { end, length } => (end - now).clamp(0, length),
            Clock::Paused { left, .. } => left,
        }
    }

    /// The length the current phase was started with.
    pub fn length(&self, cfg: &Config) -> i64 {
        match self.clock {
            Clock::Ready => cfg.length(self.phase),
            Clock::Running { length, .. } | Clock::Paused { length, .. } => length,
        }
    }

    /// Brings the timer up to `now`. Called before anything is shown or changed. True when a phase
    /// ran out.
    pub fn advance(&mut self, cfg: &Config, now: i64) -> bool {
        let Clock::Running { end, length } = self.clock else { return false };
        // The wall clock was set back: do not wait longer than the phase is.
        if end - now > length {
            self.clock = Clock::Running { end: now + length, length };
            return false;
        }
        if now < end {
            return false;
        }
        if self.phase == Phase::Focus {
            self.done = self.done.saturating_add(1);
            self.round = self.round.saturating_add(1);
        }
        self.next_phase(cfg);
        self.alert = true;
        // Start the next one from where this one ended, but only if it would still be running: a
        // timer left alone for hours must not count sessions nobody sat through.
        let length = cfg.length(self.phase);
        if cfg.auto_start && now - end < length {
            self.clock = Clock::Running { end: end + length, length };
        }
        true
    }

    /// A tap at `now`. If the phase ran out since the screen was last drawn (Grimoire holds a
    /// widget's redraw while the pen is near), the button the user saw belongs to a phase that is
    /// over, so the tap does nothing but let the alert be drawn: "Reset" must not turn out to be
    /// "Clear".
    pub fn press(&mut self, cfg: &Config, now: i64, press: Press) {
        if self.advance(cfg, now) {
            return;
        }
        match press {
            Press::Toggle => self.toggle(cfg, now),
            Press::Skip => self.skip(cfg),
            Press::Reset => self.reset(),
            Press::Elsewhere => self.alert = false,
        }
    }

    fn next_phase(&mut self, cfg: &Config) {
        self.phase = match self.phase {
            Phase::Focus if self.round >= cfg.rounds => Phase::LongBreak,
            Phase::Focus => Phase::ShortBreak,
            Phase::ShortBreak => Phase::Focus,
            Phase::LongBreak => {
                self.round = 0;
                Phase::Focus
            }
        };
        self.clock = Clock::Ready;
    }

    /// The start/pause button.
    pub fn toggle(&mut self, cfg: &Config, now: i64) {
        self.alert = false;
        self.clock = match self.clock {
            Clock::Ready => {
                let length = cfg.length(self.phase);
                Clock::Running { end: now + length, length }
            }
            Clock::Running { length, .. } => Clock::Paused { left: self.left(cfg, now), length },
            Clock::Paused { left, length } => Clock::Running { end: now + left, length },
        };
    }

    /// Goes to the next phase without counting this one.
    pub fn skip(&mut self, cfg: &Config) {
        self.alert = false;
        self.next_phase(cfg);
    }

    /// Whether `reset` would clear the counts rather than rewind the phase.
    pub fn reset_clears(&self) -> bool {
        self.clock == Clock::Ready
    }

    /// Rewinds a started phase; on one not started, clears everything.
    pub fn reset(&mut self) {
        if self.reset_clears() {
            *self = Timer::default();
        } else {
            self.alert = false;
            self.clock = Clock::Ready;
        }
    }
}

// ---- the saved state ----

pub const STATE_LEN: usize = 28;
const VERSION: u8 = 1;

impl Timer {
    pub fn encode(&self) -> [u8; STATE_LEN] {
        let (kind, a, length) = match self.clock {
            Clock::Ready => (0u8, 0, 0),
            Clock::Running { end, length } => (1, end, length),
            Clock::Paused { left, length } => (2, left, length),
        };
        let mut b = [0u8; STATE_LEN];
        b[0] = VERSION;
        b[1] = match self.phase {
            Phase::Focus => 0,
            Phase::ShortBreak => 1,
            Phase::LongBreak => 2,
        };
        b[2] = kind;
        b[3] = self.alert as u8;
        b[4..8].copy_from_slice(&self.done.to_le_bytes());
        b[8..12].copy_from_slice(&self.round.to_le_bytes());
        b[12..20].copy_from_slice(&a.to_le_bytes());
        b[20..28].copy_from_slice(&length.to_le_bytes());
        b
    }

    /// A saved timer, or None for bytes this version did not write.
    pub fn decode(b: &[u8]) -> Option<Timer> {
        if b.len() != STATE_LEN || b[0] != VERSION {
            return None;
        }
        let u32_at = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap_or_default());
        let i64_at = |i: usize| i64::from_le_bytes(b[i..i + 8].try_into().unwrap_or_default());
        let (a, length) = (i64_at(12), i64_at(20));
        let phase = match b[1] {
            0 => Phase::Focus,
            1 => Phase::ShortBreak,
            2 => Phase::LongBreak,
            _ => return None,
        };
        let sane = length > 0 && length <= 24 * 3600;
        let clock = match b[2] {
            0 => Clock::Ready,
            1 if sane && (0..i64::MAX / 2).contains(&a) => Clock::Running { end: a, length },
            2 if sane && (0..=length).contains(&a) => Clock::Paused { left: a, length },
            _ => return None,
        };
        Some(Timer { phase, clock, alert: b[3] != 0, done: u32_at(4), round: u32_at(8) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_800_000_000;

    fn cfg() -> Config {
        Config::default()
    }

    /// Starts the current phase at `now` and lets it run out; returns the time it ended.
    fn run(t: &mut Timer, c: &Config, now: i64) -> i64 {
        t.toggle(c, now);
        let end = now + c.length(t.phase);
        t.advance(c, end);
        end
    }

    #[test]
    fn counts_down_from_the_wall_clock() {
        let (c, mut t) = (cfg(), Timer::default());
        assert_eq!(t.left(&c, T), 1500);
        t.toggle(&c, T);
        t.advance(&c, T + 600);
        assert!(t.running());
        assert_eq!(t.left(&c, T + 600), 900);
    }

    #[test]
    fn pause_holds_the_time_and_resume_continues() {
        let (c, mut t) = (cfg(), Timer::default());
        t.toggle(&c, T);
        t.toggle(&c, T + 100);
        assert_eq!(t.left(&c, T + 5000), 1400);
        t.toggle(&c, T + 5000);
        assert_eq!(t.left(&c, T + 5400), 1000);
    }

    #[test]
    fn a_finished_focus_counts_and_waits_for_the_break() {
        let (c, mut t) = (cfg(), Timer::default());
        run(&mut t, &c, T);
        assert_eq!((t.phase, t.clock, t.done, t.alert), (Phase::ShortBreak, Clock::Ready, 1, true));
        t.toggle(&c, T + 2000);
        assert!(!t.alert);
    }

    #[test]
    fn every_fourth_focus_earns_a_long_break_then_the_round_restarts() {
        let (c, mut t) = (cfg(), Timer::default());
        let mut now = T;
        for n in 1..=4 {
            now = run(&mut t, &c, now);
            assert_eq!(t.phase, if n == 4 { Phase::LongBreak } else { Phase::ShortBreak });
            now = run(&mut t, &c, now);
            assert_eq!(t.phase, Phase::Focus);
        }
        assert_eq!((t.done, t.round), (4, 0));
    }

    #[test]
    fn skipping_a_focus_does_not_count_it() {
        let (c, mut t) = (cfg(), Timer::default());
        t.toggle(&c, T);
        t.skip(&c);
        assert_eq!((t.phase, t.done, t.round, t.clock), (Phase::ShortBreak, 0, 0, Clock::Ready));
    }

    #[test]
    fn reset_rewinds_first_and_clears_second() {
        let (c, mut t) = (cfg(), Timer::default());
        run(&mut t, &c, T);
        t.toggle(&c, T + 1500);
        assert!(!t.reset_clears());
        t.reset();
        assert_eq!((t.phase, t.clock, t.done), (Phase::ShortBreak, Clock::Ready, 1));
        assert!(t.reset_clears());
        t.reset();
        assert_eq!(t, Timer::default());
    }

    #[test]
    fn auto_start_carries_on_from_the_end_of_the_last_phase() {
        let (c, mut t) = (Config { auto_start: true, ..cfg() }, Timer::default());
        t.toggle(&c, T);
        t.advance(&c, T + 1500 + 20);
        assert_eq!(t.phase, Phase::ShortBreak);
        assert_eq!(t.left(&c, T + 1520), 280);
    }

    #[test]
    fn auto_start_does_not_invent_sessions_after_hours_away() {
        let (c, mut t) = (Config { auto_start: true, ..cfg() }, Timer::default());
        t.toggle(&c, T);
        t.advance(&c, T + 10 * 3600);
        assert_eq!((t.phase, t.clock, t.done), (Phase::ShortBreak, Clock::Ready, 1));
    }

    #[test]
    fn a_new_length_applies_to_a_phase_not_started_only() {
        let (mut c, mut t) = (cfg(), Timer::default());
        c.focus = 50 * 60;
        assert_eq!(t.left(&c, T), 3000);
        t.toggle(&c, T);
        c.focus = 15 * 60;
        assert_eq!((t.left(&c, T + 10), t.length(&c)), (2990, 3000));
    }

    #[test]
    fn a_clock_set_back_does_not_stretch_the_phase() {
        let (c, mut t) = (cfg(), Timer::default());
        t.toggle(&c, T);
        t.advance(&c, T - 86_400);
        assert_eq!(t.left(&c, T - 86_400), 1500);
    }

    #[test]
    fn a_tap_on_a_stale_screen_only_raises_the_alert() {
        let c = cfg();
        for press in [Press::Toggle, Press::Skip, Press::Reset, Press::Elsewhere] {
            let mut t = Timer { done: 2, round: 2, ..Timer::default() };
            t.toggle(&c, T);
            // the screen still shows the running focus session when the tap lands
            t.press(&c, T + 1501, press);
            assert_eq!((t.phase, t.clock, t.done, t.alert), (Phase::ShortBreak, Clock::Ready, 3, true), "{press:?}");
        }
    }

    #[test]
    fn a_tap_on_a_current_screen_does_what_it_says() {
        let c = cfg();
        let mut t = Timer::default();
        t.press(&c, T, Press::Toggle);
        assert!(t.running());
        t.press(&c, T + 10, Press::Elsewhere);
        assert!(t.running());
        t.press(&c, T + 20, Press::Toggle);
        assert_eq!(t.clock, Clock::Paused { left: 1480, length: 1500 });
        t.press(&c, T + 30, Press::Skip);
        assert_eq!(t.phase, Phase::ShortBreak);
        t.press(&c, T + 40, Press::Reset);
        assert_eq!(t, Timer::default());
        t.alert = true;
        t.press(&c, T + 50, Press::Elsewhere);
        assert!(!t.alert);
    }

    #[test]
    fn fewer_rounds_set_midway_brings_the_long_break_next() {
        let (mut c, mut t) = (cfg(), Timer { done: 3, round: 3, ..Timer::default() });
        c.rounds = 2;
        run(&mut t, &c, T);
        assert_eq!(t.phase, Phase::LongBreak);
    }

    #[test]
    fn state_round_trips_and_rejects_foreign_bytes() {
        let c = cfg();
        let mut t = Timer::default();
        for _ in 0..3 {
            assert_eq!(Timer::decode(&t.encode()), Some(t));
            t.toggle(&c, T);
        }
        run(&mut t, &c, T);
        assert_eq!(Timer::decode(&t.encode()), Some(t));
        assert_eq!(Timer::decode(&[]), None);
        assert_eq!(Timer::decode(&[9; STATE_LEN]), None);
    }
}
