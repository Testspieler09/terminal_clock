#[derive(Clone, Copy)]
pub enum ApplicationState {
    /// The clock is running and displayed for the user
    RunningClock,

    /// Run the pomodoro timer. Using the clock for display
    RunningPomodoro,

    /// Run the timer. Using the clock for display
    RunningTimer,

    /// Run the stopwatch. Using the clock for display
    RunningStopwatch,

    /// The hero menu (TerminalClock title, Settings, Help, Quit) is rendered
    ShowingHero,

    /// The help box is rendered and displayed for the user
    ShowingHelp,

    /// The settings menu is rendered and displayed for the user
    ShowingSettings,

    /// Fireworks Easteregg
    ShowingFirework,

    /// The program finished successfully
    Finished,
}

impl ApplicationState {
    pub fn prev_clock_state(&self) -> Self {
        match self {
            ApplicationState::RunningClock => ApplicationState::RunningPomodoro,
            ApplicationState::RunningPomodoro => ApplicationState::RunningTimer,
            ApplicationState::RunningTimer => ApplicationState::RunningStopwatch,
            ApplicationState::RunningStopwatch => ApplicationState::RunningClock,
            ApplicationState::ShowingHero
            | ApplicationState::ShowingHelp
            | ApplicationState::ShowingSettings
            | ApplicationState::ShowingFirework
            | ApplicationState::Finished => unreachable!(),
        }
    }

    pub fn next_clock_state(&self) -> Self {
        match self {
            ApplicationState::RunningClock => ApplicationState::RunningStopwatch,
            ApplicationState::RunningPomodoro => ApplicationState::RunningClock,
            ApplicationState::RunningTimer => ApplicationState::RunningPomodoro,
            ApplicationState::RunningStopwatch => ApplicationState::RunningTimer,
            ApplicationState::ShowingHero
            | ApplicationState::ShowingHelp
            | ApplicationState::ShowingSettings
            | ApplicationState::ShowingFirework
            | ApplicationState::Finished => unreachable!(),
        }
    }
}
