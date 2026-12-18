use ratatui::{
    crossterm::event::KeyEvent,
    prelude::{Alignment, Buffer, Constraint, Layout, Rect, Stylize},
    style::Style,
    text::{Line, Span},
    widgets::Widget,
};
use tc_models::color_theme::ThemeColor;

use crate::{
    TuiAction, TuiState, assets,
    tui_models::{
        selector::{SelectorState, SettingsSelector},
        settings::Setting,
        tui_traits::TcWidget,
    },
};

/// The [`FilePathSelector`] is always disabled for now.
/// I will not implement a filepicker into this application.
pub(crate) struct FilePathSelector {
    selector_state: SelectorState,
    setting: Setting,
}

impl FilePathSelector {
    pub fn new(setting: Setting) -> FilePathSelector {
        FilePathSelector {
            selector_state: SelectorState::Inactive,
            setting,
        }
    }
}

impl SettingsSelector for FilePathSelector {
    fn handle_keys(&mut self, _: KeyEvent) -> Option<TuiAction> {
        None
    }

    fn set_to_active(&mut self) {
        self.selector_state = SelectorState::Active;
    }

    fn set_to_inactive(&mut self) {
        self.selector_state = SelectorState::Inactive;
    }
}

impl TcWidget<'_> for &FilePathSelector {
    fn render(self, area: Rect, buf: &mut Buffer, state: &TuiState) {
        let theme = assets().get_color_theme(state.color_theme_idx);

        let default_color = *theme.get(&ThemeColor::Foreground);
        let border_color = *theme.get(&ThemeColor::Borders);
        let background_color = *theme.get(&ThemeColor::Background);

        let default_style = Style::default().fg(default_color);

        let style = if self.selector_state == SelectorState::Active {
            Style::default().fg(background_color).bg(border_color)
        } else {
            default_style
        };

        let [title_row_section, bottom_row_section] =
            Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);
        let [left_section, text_middle_section, right_section] = Layout::horizontal([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(3),
        ])
        .areas(bottom_row_section);

        Line::from(vec![Span::from(self.setting.as_ref()).style(style.bold())])
            .alignment(Alignment::Center)
            .style(style)
            .render(title_row_section, buf);

        Span::from("   ").style(style).render(left_section, buf);
        Line::from("\"\"")
            .alignment(Alignment::Center)
            .style(style)
            .render(text_middle_section, buf);
        Span::from("   ").style(style).render(right_section, buf);
    }
}
