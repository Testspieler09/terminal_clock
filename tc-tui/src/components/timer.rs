use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use chrono::{DateTime, Local, Timelike};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::helpers::try_ring_bell;

#[derive(PartialEq, Eq)]
enum TimerPhase {
    NotStarted,
    Running,
    Paused,
    Finished,
}

pub struct TimerConfig {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
    pub alarm_path: Option<PathBuf>,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            hours: 0,
            minutes: 5,
            seconds: 0,
            alarm_path: None,
        }
    }
}

struct TimerState {
    pub phase: TimerPhase,
    pub remaining_secs: u64,
}

pub struct NormalTimer {
    pub config: TimerConfig,
    state: TimerState,
    last_tick: Instant,
}

impl Default for NormalTimer {
    fn default() -> Self {
        NormalTimer::new(TimerConfig::default())
    }
}

impl NormalTimer {
    pub fn new(config: TimerConfig) -> Self {
        let (h, m, s) = (
            config.hours as u64,
            config.minutes as u64,
            config.seconds as u64,
        );
        Self {
            config,
            state: TimerState {
                phase: TimerPhase::NotStarted,
                remaining_secs: h * 60 * 60 + m * 60 + s,
            },
            last_tick: Instant::now(),
        }
    }

    pub fn tick(&mut self) {
        if matches!(
            self.state.phase,
            TimerPhase::NotStarted | TimerPhase::Paused | TimerPhase::Finished
        ) {
            self.last_tick = Instant::now();
            return;
        }

        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick);

        if elapsed >= Duration::from_secs(1) {
            let elapsed_secs = elapsed.as_secs();
            self.last_tick += Duration::from_secs(elapsed_secs);

            self.state.remaining_secs = self.state.remaining_secs.saturating_sub(elapsed_secs);

            if self.state.remaining_secs == 0 {
                self.state.phase = TimerPhase::Finished;
                self.play_timer_end_sound();
            }
        }
    }

    fn play_timer_end_sound(&self) {
        if let Some(ref path) = self.config.alarm_path {
            // TODO: use the rodio crate for this
            todo!()
        } else {
            let _ = try_ring_bell();
        }
    }

    pub(crate) fn get_timestamp(&self) -> DateTime<Local> {
        let hours = self.state.remaining_secs / 3600;
        let minutes = (self.state.remaining_secs % 3600) / 60;
        let seconds = self.state.remaining_secs % 60;

        Local::now()
            .with_hour(hours as u32)
            .unwrap()
            .with_minute(minutes as u32)
            .unwrap()
            .with_second(seconds as u32)
            .unwrap()
            .with_nanosecond(0)
            .unwrap()
    }

    fn toggle_phase(&mut self) {
        match self.state.phase {
            TimerPhase::Running => self.state.phase = TimerPhase::Paused,
            TimerPhase::Paused | TimerPhase::NotStarted => self.state.phase = TimerPhase::Running,
            TimerPhase::Finished => {
                self.reset();
                self.state.phase = TimerPhase::Running;
            }
        }
    }

    fn reset(&mut self) {
        self.state.phase = TimerPhase::NotStarted;
        self.state.remaining_secs = self.config.hours as u64 * 60 * 60
            + self.config.minutes as u64 * 60
            + self.config.seconds as u64;
    }

    pub(crate) fn handle_timer_keys(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char(' ') | KeyCode::Pause => self.toggle_phase(),
            KeyCode::Char('r') | KeyCode::Char('R') => self.reset(),
            _ => {}
        }
    }
}
