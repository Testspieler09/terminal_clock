use ratatui::{
    crossterm::event::{KeyCode, KeyEvent},
    prelude::{Alignment, Buffer, Constraint, Layout, Rect},
    style::Style,
    symbols::{
        border::{ROUNDED, Set},
        line::NORMAL,
    },
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Widget, Wrap},
};
use strum::{AsRefStr, EnumIter, IntoEnumIterator};
use tc_models::color_theme::ThemeColor;

use crate::{
    TuiState, animated_selector_pat, assets,
    helpers::generate_title,
    tui_models::{
        selector::{Selector, SelectorState, SelectorType, SettingsSelector},
        settings::Setting,
        tui_constants::{
            COLOR_TAB_CONFIG, GENERAL_TAB_CONFIG, POMODORO_TAB_CONFIG, STOPWATCH_TAB_CONFIG,
            TIMER_TAB_CONFIG,
        },
        tui_traits::{Dimensions, TcWidget},
    },
};

pub(crate) struct SelectorConfig<'a> {
    pub setting: Setting,
    pub description: &'a [&'a str],
}

enum PrimitiveTabNavigationOperation {
    Next,
    Prev,
}

#[derive(EnumIter, Clone, Copy, AsRefStr)]
pub(crate) enum SettingsTab {
    General(u16),
    Pomodoro(u16),
    Timer(u16),
    Stopwatch(u16),
    Color(u16),
}

impl Default for SettingsTab {
    fn default() -> Self {
        SettingsTab::General(0)
    }
}

impl PartialEq for SettingsTab {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::General(_), Self::General(_))
                | (Self::Pomodoro(_), Self::Pomodoro(_))
                | (Self::Timer(_), Self::Timer(_))
                | (Self::Stopwatch(_), Self::Stopwatch(_))
                | (Self::Color(_), Self::Color(_))
        )
    }
}

pub(crate) struct SettingMenu {
    current_tab: SettingsTab,

    /// All the selectors for the options available to the user
    general_tab_selectors: Vec<Selector>,
    pomodoro_tab_selectors: Vec<Selector>,
    timer_tab_selectors: Vec<Selector>,
    stopwatch_tab_selectors: Vec<Selector>,
    color_tab_selectors: Vec<Selector>,

    height: u16,
    width: u16,

    active_desc: String,
}

impl SettingMenu {
    pub fn new() -> SettingMenu {
        let general_tab_selectors: Vec<Selector> = GENERAL_TAB_CONFIG
            .iter()
            .enumerate()
            .map(|(idx, config)| {
                let selector_state = if idx == 0 {
                    SelectorState::Active
                } else {
                    SelectorState::Inactive
                };
                Selector::create_selector_from_setting(config.setting, selector_state)
            })
            .collect();
        let pomodoro_tab_selectors: Vec<Selector> = POMODORO_TAB_CONFIG
            .iter()
            .map(|config| {
                Selector::create_selector_from_setting(config.setting, SelectorState::Inactive)
            })
            .collect();
        let timer_tab_selectors: Vec<Selector> = TIMER_TAB_CONFIG
            .iter()
            .map(|config| {
                Selector::create_selector_from_setting(config.setting, SelectorState::Inactive)
            })
            .collect();
        let stopwatch_tab_selectors: Vec<Selector> = STOPWATCH_TAB_CONFIG
            .iter()
            .map(|config| {
                Selector::create_selector_from_setting(config.setting, SelectorState::Inactive)
            })
            .collect();
        let color_tab_selectors: Vec<Selector> = COLOR_TAB_CONFIG
            .iter()
            .map(|config| {
                Selector::create_selector_from_setting(config.setting, SelectorState::Inactive)
            })
            .collect();

        let mut menu = SettingMenu {
            current_tab: SettingsTab::default(),
            general_tab_selectors,
            pomodoro_tab_selectors,
            timer_tab_selectors,
            stopwatch_tab_selectors,
            color_tab_selectors,
            height: 40u16,
            width: 90u16,
            active_desc: String::new(),
        };

        menu.update_active_description();
        menu
    }

    pub fn current_selector(&self) -> Option<&Selector> {
        let (selectors, idx) = match self.current_tab {
            SettingsTab::General(idx) => (&self.general_tab_selectors, idx),
            SettingsTab::Pomodoro(idx) => (&self.pomodoro_tab_selectors, idx),
            SettingsTab::Timer(idx) => (&self.timer_tab_selectors, idx),
            SettingsTab::Stopwatch(idx) => (&self.stopwatch_tab_selectors, idx),
            SettingsTab::Color(idx) => (&self.color_tab_selectors, idx),
        };

        selectors.get(idx as usize)
    }

    pub fn is_animating(&self) -> bool {
        self.current_selector()
            .is_some_and(|selector| matches!(selector.into(), animated_selector_pat!()))
    }

    fn update_active_description(&mut self) {
        self.active_desc = match self.current_tab {
            SettingsTab::General(idx) => GENERAL_TAB_CONFIG
                .get(idx as usize)
                .map(|c| c.description.join("\n")),
            SettingsTab::Pomodoro(idx) => POMODORO_TAB_CONFIG
                .get(idx as usize)
                .map(|c| c.description.join("\n")),
            SettingsTab::Timer(idx) => TIMER_TAB_CONFIG
                .get(idx as usize)
                .map(|c| c.description.join("\n")),
            SettingsTab::Stopwatch(idx) => STOPWATCH_TAB_CONFIG
                .get(idx as usize)
                .map(|c| c.description.join("\n")),
            SettingsTab::Color(idx) => COLOR_TAB_CONFIG
                .get(idx as usize)
                .map(|c| c.description.join("\n")),
        }
        .unwrap_or_default();
    }

    fn reset_tab_page(&mut self) {
        self.general_tab_selectors
            .iter_mut()
            .chain(self.pomodoro_tab_selectors.iter_mut())
            .chain(self.color_tab_selectors.iter_mut())
            .for_each(|selector: &mut Selector| {
                selector.set_to_inactive();
            });

        match self.current_tab {
            SettingsTab::General(_) => self.general_tab_selectors[0].set_to_active(),
            SettingsTab::Pomodoro(_) => self.pomodoro_tab_selectors[0].set_to_active(),
            SettingsTab::Timer(_) => self.timer_tab_selectors[0].set_to_active(),
            SettingsTab::Stopwatch(_) => self.stopwatch_tab_selectors[0].set_to_active(),
            SettingsTab::Color(_) => self.color_tab_selectors[0].set_to_active(),
        };

        self.update_active_description();
    }

    fn display_tab(&mut self, tab: SettingsTab) {
        self.current_tab = tab;
        self.reset_tab_page();
    }

    fn next_tab(&mut self) {
        self.current_tab = SettingsTab::iter()
            .cycle()
            .skip_while(|tab| *tab != self.current_tab)
            .nth(1)
            .unwrap();
        self.reset_tab_page();
    }

    fn prev_tab(&mut self) {
        let tabs = SettingsTab::iter().collect::<Vec<_>>();
        let current_position = tabs
            .iter()
            .position(|tab| *tab == self.current_tab)
            .unwrap();

        let previous_position = if current_position == 0 {
            tabs.len() - 1
        } else {
            current_position - 1
        };

        self.current_tab = tabs[previous_position];
        self.reset_tab_page();
    }

    fn update_option_index(&mut self, operation: PrimitiveTabNavigationOperation) {
        self.current_tab = match self.current_tab {
            SettingsTab::General(option_idx) => {
                self.general_tab_selectors[option_idx as usize].set_to_inactive();
                let new_idx = Self::update_index(option_idx, operation, GENERAL_TAB_CONFIG.len());
                self.general_tab_selectors[new_idx as usize].set_to_active();

                SettingsTab::General(new_idx)
            }
            SettingsTab::Pomodoro(option_idx) => {
                self.pomodoro_tab_selectors[option_idx as usize].set_to_inactive();
                let new_idx = Self::update_index(option_idx, operation, POMODORO_TAB_CONFIG.len());
                self.pomodoro_tab_selectors[new_idx as usize].set_to_active();

                SettingsTab::Pomodoro(new_idx)
            }
            SettingsTab::Timer(option_idx) => {
                self.timer_tab_selectors[option_idx as usize].set_to_inactive();
                let new_idx = Self::update_index(option_idx, operation, TIMER_TAB_CONFIG.len());
                self.timer_tab_selectors[new_idx as usize].set_to_active();

                SettingsTab::Timer(new_idx)
            }
            SettingsTab::Stopwatch(option_idx) => {
                self.stopwatch_tab_selectors[option_idx as usize].set_to_inactive();
                let new_idx = Self::update_index(option_idx, operation, STOPWATCH_TAB_CONFIG.len());
                self.stopwatch_tab_selectors[new_idx as usize].set_to_active();

                SettingsTab::Stopwatch(new_idx)
            }
            SettingsTab::Color(option_idx) => {
                self.color_tab_selectors[option_idx as usize].set_to_inactive();
                let new_idx = Self::update_index(option_idx, operation, COLOR_TAB_CONFIG.len());
                self.color_tab_selectors[new_idx as usize].set_to_active();

                SettingsTab::Color(new_idx)
            }
        };

        self.update_active_description();
    }

    fn update_index(
        current_index: u16,
        operation: PrimitiveTabNavigationOperation,
        max_len: usize,
    ) -> u16 {
        let max_len = max_len as u16;
        if matches!(operation, PrimitiveTabNavigationOperation::Next) {
            (current_index + 1) % max_len
        } else if current_index == 0 {
            max_len - 1
        } else {
            current_index - 1
        }
    }

    fn next_settings_option(&mut self) {
        self.update_option_index(PrimitiveTabNavigationOperation::Next);
    }

    fn prev_settings_option(&mut self) {
        self.update_option_index(PrimitiveTabNavigationOperation::Prev);
    }

    pub fn tick(&mut self) {
        match self.current_tab {
            SettingsTab::General(idx) => self.general_tab_selectors[idx as usize].tick(),
            SettingsTab::Pomodoro(idx) => self.pomodoro_tab_selectors[idx as usize].tick(),
            SettingsTab::Timer(idx) => self.timer_tab_selectors[idx as usize].tick(),
            SettingsTab::Stopwatch(idx) => self.stopwatch_tab_selectors[idx as usize].tick(),
            SettingsTab::Color(idx) => self.color_tab_selectors[idx as usize].tick(),
        }
    }

    fn render_current_tab(&self, lhs: Rect, rhs: Rect, buf: &mut Buffer, state: &TuiState) {
        let (selectors, idx, content) = match self.current_tab {
            SettingsTab::General(selected_idx) => (
                &self.general_tab_selectors,
                selected_idx,
                GENERAL_TAB_CONFIG,
            ),
            SettingsTab::Pomodoro(selected_idx) => (
                &self.pomodoro_tab_selectors,
                selected_idx,
                POMODORO_TAB_CONFIG,
            ),
            SettingsTab::Timer(selected_idx) => {
                (&self.timer_tab_selectors, selected_idx, TIMER_TAB_CONFIG)
            }
            SettingsTab::Stopwatch(selected_idx) => (
                &self.stopwatch_tab_selectors,
                selected_idx,
                STOPWATCH_TAB_CONFIG,
            ),
            SettingsTab::Color(selected_idx) => {
                (&self.color_tab_selectors, selected_idx, COLOR_TAB_CONFIG)
            }
        };

        let constraints = vec![Constraint::Length(2); selectors.len()];

        let layout = Layout::vertical(constraints).split(lhs);

        selectors
            .iter()
            .enumerate()
            .for_each(|(i, selector): (usize, &Selector)| {
                if i < layout.len() {
                    selector.render(layout[i], buf, state);
                }
            });

        if let Some(config) = content.get(idx as usize) {
            let theme = assets().get_color_theme(state.color_theme_idx);

            let desc_text = config.description.join("\n");

            let padded_area = Rect {
                x: rhs.x + 1,
                width: rhs.width.saturating_sub(1),
                ..rhs
            };

            Paragraph::new(desc_text.as_str())
                .wrap(Wrap { trim: true })
                .style(Style::default().fg(*theme.get(&ThemeColor::Foreground)))
                .render(padded_area, buf);
        }
    }

    fn render_tabs(&self, area: Rect, buf: &mut Buffer, fg_style: Style, border_style: Style) {
        let tabs: Vec<_> = SettingsTab::iter().collect();

        let constraints = vec![Constraint::Fill(1); tabs.len()];

        let areas = Layout::horizontal(constraints).split(area);

        for (i, (tab, area)) in tabs.iter().zip(areas.iter()).enumerate() {
            let is_active = *tab == self.current_tab;

            let text = if is_active {
                Line::from(vec![
                    Span::styled("[", border_style),
                    Span::raw(tab.as_ref()),
                    Span::styled("]", border_style),
                ])
            } else {
                Line::from(vec![
                    Span::styled(format!("{}", i + 1), border_style),
                    Span::styled(format!("{} ", tab.as_ref()), fg_style),
                ])
            };

            text.alignment(Alignment::Center).render(*area, buf);
        }
    }

    fn render_content_blocks(
        interactive_area: Rect,
        description_area: Rect,
        buf: &mut Buffer,
        fg_style: Style,
        border_style: Style,
    ) -> (Rect, Rect) {
        let interactive_block = Block::default()
            .borders(Borders::TOP | Borders::LEFT | Borders::BOTTOM)
            .border_set(Set {
                top_left: NORMAL.vertical_right,
                ..ROUNDED
            })
            .style(fg_style)
            .border_style(border_style);

        let description_block = Block::bordered()
            .border_set(Set {
                top_left: NORMAL.horizontal_down,
                top_right: NORMAL.vertical_left,
                bottom_left: NORMAL.horizontal_up,
                ..ROUNDED
            })
            .style(fg_style)
            .border_style(border_style);

        let interactive_inner = interactive_block.inner(interactive_area);
        let description_inner = description_block.inner(description_area);

        interactive_block.render(interactive_area, buf);
        description_block.render(description_area, buf);

        (interactive_inner, description_inner)
    }

    pub fn handle_setting_keys(&mut self, key_event: KeyEvent, state: &mut TuiState) {
        let mut pending_action = None;

        match key_event.code {
            KeyCode::Char('j') | KeyCode::Down => self.next_settings_option(),
            KeyCode::Char('k') | KeyCode::Up => self.prev_settings_option(),
            KeyCode::Tab => self.next_tab(),
            KeyCode::BackTab => self.prev_tab(),
            KeyCode::Char('1') => self.display_tab(SettingsTab::General(0)),
            KeyCode::Char('2') => self.display_tab(SettingsTab::Pomodoro(0)),
            KeyCode::Char('3') => self.display_tab(SettingsTab::Timer(0)),
            KeyCode::Char('4') => self.display_tab(SettingsTab::Stopwatch(0)),
            KeyCode::Char('5') => self.display_tab(SettingsTab::Color(0)),
            KeyCode::Char('s') => state.exit_overlay(),
            _ => {
                pending_action = match self.current_tab {
                    SettingsTab::General(idx) => {
                        self.general_tab_selectors[idx as usize].handle_keys(key_event)
                    }
                    SettingsTab::Pomodoro(idx) => {
                        self.pomodoro_tab_selectors[idx as usize].handle_keys(key_event)
                    }
                    SettingsTab::Timer(idx) => {
                        self.timer_tab_selectors[idx as usize].handle_keys(key_event)
                    }
                    SettingsTab::Stopwatch(idx) => {
                        self.stopwatch_tab_selectors[idx as usize].handle_keys(key_event)
                    }
                    SettingsTab::Color(idx) => {
                        self.color_tab_selectors[idx as usize].handle_keys(key_event)
                    }
                };
            }
        }

        if let Some(action) = pending_action
            && let Err(e) = state.action_tx.send(action)
        {
            panic!(
                "Receiver should never close before application.\nError: {}",
                e
            );
        }
    }
}

impl Dimensions for &SettingMenu {
    fn height(&self) -> u16 {
        self.height
    }

    fn width(&self) -> u16 {
        self.width
    }
}

impl TcWidget<'_> for &SettingMenu {
    fn render(self, area: Rect, buf: &mut Buffer, state: &TuiState) {
        let theme = assets().get_color_theme(state.color_theme_idx);

        // Color Settings for this widget
        let fg_color = *theme.get(&ThemeColor::Foreground);
        let border_color = *theme.get(&ThemeColor::Borders);

        let fg_style = Style::default().fg(fg_color);
        let border_style = Style::default().fg(border_color);

        let settings_block = Block::bordered()
            .title(generate_title("tab➔".to_string(), fg_color))
            .style(fg_style)
            .border_type(BorderType::Rounded)
            .border_style(border_style);

        settings_block.render(area, buf);

        let [_, header_section, content_section] = Layout::vertical([
            // This constraint is in place, to avoid writing the
            // tab labels over the border of the settings box
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .areas(area);

        self.render_tabs(header_section, buf, fg_style, border_style);

        let [interactive_section, description_section] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Fill(2)]).areas(content_section);

        let (inner_interactive_block, inner_description_block) = SettingMenu::render_content_blocks(
            interactive_section,
            description_section,
            buf,
            fg_style,
            border_style,
        );

        self.render_current_tab(inner_interactive_block, inner_description_block, buf, state);
    }
}
