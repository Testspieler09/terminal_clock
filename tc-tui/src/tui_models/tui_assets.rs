use std::path::Path;

use crossterm::event::EventStream;
use tc_user_config_loader::app_config_loader::AppConfigLoader;
use tokio::sync::mpsc::unbounded_channel;

use crate::{
    TuiAction,
    components::{pomodoro::PomodoroTimer, timer::NormalTimer},
    tui_models::{
        application::ApplicationState,
        clock::ClockState,
        tui::{TuiAssets, TuiState},
    },
};

impl TuiAssets {
    pub fn initial_state(&self, config_path: &Path, refresh_rate_arg: u16) -> TuiState {
        let config = AppConfigLoader::load(config_path);

        let clock_face_idx = config
            .clock_face
            .as_deref()
            .and_then(|name| self.clock_faces.iter().position(|c| c.get_name() == name))
            .unwrap_or(0) as u16;

        let color_theme_idx = config
            .color_theme
            .as_deref()
            .and_then(|name| self.color_themes.iter().position(|t| t.get_name() == name))
            .unwrap_or(0) as u16;

        let clock_time_fmt = config.time_format.unwrap_or_default();

        let quote_idx = if config.show_quote.unwrap_or(true) && !self.quotes.is_empty() {
            Some(self.initial_quote_idx.unwrap_or(0))
        } else {
            None
        };

        // CLI arg takes priority over config file only if it differs from the default
        let refresh_rate = if refresh_rate_arg != 500 {
            refresh_rate_arg
        } else {
            config.refresh_rate.unwrap_or(500)
        };

        let (action_tx, action_rx) = unbounded_channel::<TuiAction>();

        TuiState {
            application_state: ApplicationState::RunningClock,
            previous_state: None,
            clock_state: ClockState {
                clock_face_idx,
                clock_time_fmt,
            },
            action_tx,
            action_rx,
            color_theme_idx,
            quote_idx,
            pomodoro: PomodoroTimer::default(),
            timer: NormalTimer::default(),
            refresh_rate,
            needed_width: 0,
            needed_height: 0,
            events: EventStream::new(),
        }
    }
}
