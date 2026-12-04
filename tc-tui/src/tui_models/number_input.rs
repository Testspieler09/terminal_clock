#[derive(Clone, Copy)]
pub(crate) enum NumericValue {
    // General
    RefreshRate,

    // Pomodoro
    TotalSessions,
    SessionsBeforeLongBreak,
    WorkDuration,
    ShortBreakDuration,
    LongBreakDuration,

    // Timer
    TimerHours,
    TimerMinutes,
    TimerSeconds,
    // Stopwatch
}

impl NumericValue {
    pub fn derive_config(self) -> NumberSelectorConfig {
        match self {
            Self::RefreshRate => NumberSelectorConfig {
                preset_interval: 100,
                upper_clamp: 2000,
            },
            Self::WorkDuration
            | Self::ShortBreakDuration
            | Self::LongBreakDuration
            | Self::SessionsBeforeLongBreak
            | Self::TotalSessions => NumberSelectorConfig {
                preset_interval: 1,
                upper_clamp: 50,
            },
            NumericValue::TimerHours => NumberSelectorConfig {
                preset_interval: 1,
                upper_clamp: 24,
            },
            NumericValue::TimerMinutes => NumberSelectorConfig {
                preset_interval: 1,
                upper_clamp: 59,
            },
            NumericValue::TimerSeconds => NumberSelectorConfig {
                preset_interval: 1,
                upper_clamp: 59,
            },
        }
    }
}

pub(crate) struct NumberSelectorConfig {
    pub preset_interval: u16,
    pub upper_clamp: u64,
}
