use std::path::PathBuf;

use crossterm::event::EventStream;
use tc_models::{clock::Clock, color_theme::ColorTheme, quote::Quote};
use tc_user_config_loader::{
    clock_face_loader::ClockFaceLoader, color_theme_loader::ColorThemeLoader,
    quote_loader::QuoteLoader,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{
    Result,
    components::{
        fireworks::FireworksAnimation, help_box::HelpBox, hero::Hero, logo::Logo,
        pomodoro::PomodoroTimer, settings_menu::SettingMenu, timer::NormalTimer,
    },
    tui_models::{application::ApplicationState, clock::ClockState, tui_action::TuiAction},
};

pub struct TuiAssets {
    pub color_themes: Vec<ColorTheme>,
    pub clock_faces: Vec<Clock>,
    pub quotes: Vec<Quote>,
    pub initial_quote_idx: Option<u16>,
}

impl TuiAssets {
    pub fn try_new(config_path: PathBuf) -> Result<TuiAssets> {
        let (quotes, initial_quote_idx) = QuoteLoader::load_quotes(&config_path)?;
        Ok(TuiAssets {
            color_themes: ColorThemeLoader::load_color_themes(&config_path)?,
            clock_faces: ClockFaceLoader::load_clockfaces(&config_path)?,
            quotes,
            initial_quote_idx,
        })
    }

    pub fn get_clock(&self, clock_idx: u16) -> &Clock {
        self.clock_faces
            .get(clock_idx as usize)
            .expect("The clock_idx should never be out of range")
    }

    pub fn get_color_theme(&self, color_theme_idx: u16) -> &ColorTheme {
        self.color_themes
            .get(color_theme_idx as usize)
            .expect("The color_theme_idx should never be out of range")
    }

    pub fn get_quote(&self, quote_idx: Option<u16>) -> Option<&Quote> {
        quote_idx.and_then(|idx| self.quotes.get(idx as usize))
    }
}

pub struct TuiState {
    pub application_state: ApplicationState,
    pub previous_state: Option<ApplicationState>,
    pub action_tx: UnboundedSender<TuiAction>,
    pub action_rx: UnboundedReceiver<TuiAction>,
    pub color_theme_idx: u16,
    pub clock_state: ClockState,
    pub quote_idx: Option<u16>,
    pub pomodoro: PomodoroTimer,
    pub timer: NormalTimer,
    // pub stopwatch: StopWatch,
    pub refresh_rate: u16,
    pub needed_width: u16,
    pub needed_height: u16,
    pub events: EventStream,
}

impl TuiState {
    /// Transition into the [`ApplicationState`] provided and save the last state
    /// for returning to it.
    ///
    /// E.g. if we open the settings from the hero we want to jump back to
    /// the hero overlay opn closing the settings menu and not the clock.
    pub fn enter_overlay(&mut self, overlay: ApplicationState) {
        self.previous_state = Some(self.application_state);
        self.application_state = overlay;
    }

    /// Load the overlay the user came from.
    /// This is not a call stack but just one value saved in
    /// [`previous_state`] defaulting to [`ApplicationState::RunningClock`]
    /// if the [`previous_state`] is [`None`]
    pub fn exit_overlay(&mut self) {
        self.application_state = self
            .previous_state
            .take()
            .unwrap_or(ApplicationState::RunningClock);
    }

    /// This function should be called whenever the configuration of a clock gets updated
    pub fn reset_clock(&mut self, clock: ApplicationState) {
        match clock {
            ApplicationState::RunningPomodoro => self.pomodoro.reset(),
            ApplicationState::RunningTimer => self.timer.reset(),
            ApplicationState::RunningStopwatch => {} /* self.stopwatch.reset() */,
            ApplicationState::RunningClock
            | ApplicationState::ShowingHero
            | ApplicationState::ShowingHelp
            | ApplicationState::ShowingSettings
            | ApplicationState::ShowingFirework
            | ApplicationState::Finished => unreachable!(
                "The reset_clock function should only be called with a clock ApplicationState"
            ),
        }
    }
}

pub(crate) struct TuiComponents {
    pub help_box: HelpBox,
    pub settings_menu: SettingMenu,
    pub hero: Hero,
    pub logo: Logo,
    pub firework_animation: FireworksAnimation,
}

impl TuiComponents {
    pub fn new() -> TuiComponents {
        TuiComponents {
            help_box: HelpBox::new(),
            settings_menu: SettingMenu::new(),
            hero: Hero::default(),
            logo: Logo::default(),
            firework_animation: FireworksAnimation::new(),
        }
    }
}
