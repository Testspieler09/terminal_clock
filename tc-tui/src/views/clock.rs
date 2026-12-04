use chrono::{DateTime, Local};
use ratatui::{
    Frame,
    layout::Rect,
    prelude::{Constraint, Widget},
    text::Span,
};
use tc_models::{clock::ClockBehaviour, quote::Quote};

use crate::{
    ApplicationState, TuiState, assets,
    components::fallback_terminal_too_small::FallbackView,
    helpers::{
        center_widget, center_widget_horizontally, unstable_widget_fits_frame, widget_fits_frame,
    },
    tui_models::tui_traits::{Dimensions, TcWidget},
};

type SubsectionCtx<'a> = Option<(SubSectionWidget<'a>, Rect, bool)>;

enum SubSectionWidget<'a> {
    Default(&'a Quote),
    Pomodoro,
    Timer,
    Stopwatch,
}

impl<'a> TcWidget<'a> for SubSectionWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer, state: &'a TuiState) {
        match self {
            SubSectionWidget::Default(quote) => quote.render(area, buf, state),
            SubSectionWidget::Pomodoro => Span::from("pomodoro view").render(area, buf),
            SubSectionWidget::Timer => Span::from("timer view").render(area, buf),
            SubSectionWidget::Stopwatch => Span::from("stopwatch view").render(area, buf),
        }
    }
}

/// Each clock variant has its own use case for the quote section below the main ascii clock.
/// This function is meant to decouple the [`render_clock_view`] function from the
/// setup for this section.
fn get_subsection_ctx<'a>(
    state: &TuiState,
    frame: &mut Frame<'_>,
    clock_area: Rect,
) -> SubsectionCtx<'a> {
    let tui_assets = assets();

    match state.application_state {
        ApplicationState::RunningClock /* | ApplicationState::RunningTimer */ => {
            let quote = tui_assets.get_quote(state.quote_idx);
            quote.map(|quote| {
                let qw = quote.width();
                let qh = quote.height();
                let quote_area = center_widget_horizontally(
                    frame.area(),
                    Constraint::Length(qw),
                    Constraint::Length(qh),
                    clock_area.y + clock_area.height + 1,
                );
                let overflows = widget_fits_frame(frame, quote, quote_area);
                (SubSectionWidget::Default(quote), quote_area, overflows)
            })
        }
        ApplicationState::RunningPomodoro => Some((SubSectionWidget::Pomodoro, frame.area(), false)),
        ApplicationState::RunningTimer => Some((SubSectionWidget::Timer, frame.area(), false)),
        ApplicationState::RunningStopwatch => Some((SubSectionWidget::Stopwatch, frame.area(), false)),
        ApplicationState::ShowingHero
        | ApplicationState::ShowingHelp
        | ApplicationState::ShowingSettings
        | ApplicationState::ShowingFirework
        | ApplicationState::Finished => unreachable!(),
    }
}

fn get_timestamp(state: &TuiState) -> DateTime<Local> {
    if matches!(state.application_state, ApplicationState::RunningPomodoro) {
        state.pomodoro.get_timestamp()
    } else if matches!(state.application_state, ApplicationState::RunningTimer) {
        state.timer.get_timestamp()
    // }else if matches!(state.application_state, ApplicationState::RunningStopwatch){
    // state.stopwatch.get_timestamp()
    } else {
        Local::now()
    }
}

pub(crate) fn render_clock_view(frame: &mut Frame<'_>, state: &TuiState) {
    let tui_assets = assets();
    let frame_area = frame.area();

    let clock = tui_assets.get_clock(state.clock_state.clock_face_idx);
    let color_theme = tui_assets.get_color_theme(state.color_theme_idx);

    let (clock_widget, clock_w, clock_h) = clock.generate_clock_face_with_dimensions(
        color_theme,
        state.clock_state.clock_time_fmt,
        get_timestamp(state),
    );
    let clock_area = center_widget(
        frame_area,
        Constraint::Length(clock_w as u16),
        Constraint::Length(clock_h as u16),
    );
    let clock_overflows =
        unstable_widget_fits_frame(frame, (clock_w as u16, clock_h as u16), clock_area);

    let subsection_ctx = get_subsection_ctx(state, frame, clock_area);

    let needs_fallback =
        clock_overflows || subsection_ctx.as_ref().map(|(_, _, o)| *o).unwrap_or(false);
    if needs_fallback {
        let fallback_view = FallbackView;
        fallback_view.render(frame_area, frame.buffer_mut(), state);

        return;
    }

    frame.render_widget(clock_widget, clock_area);
    if let Some((subsection_widget, subsection_area, _)) = subsection_ctx {
        subsection_widget.render(subsection_area, frame.buffer_mut(), state);
    }
}
