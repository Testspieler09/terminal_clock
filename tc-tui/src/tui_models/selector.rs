use ratatui::{
    crossterm::event::KeyEvent,
    prelude::{Buffer, Rect},
};
use strum::IntoEnumIterator;
use tc_models::clock::TimeFormat;

use crate::{
    assets,
    components::{
        carousel_selector::CarouselSelector, color_selector::ColorSelector,
        file_path_selector::FilePathSelector, number_selector::NumberSelector,
    },
    tui_models::{
        selectable_item::SelectableItem,
        settings::Setting,
        tui::TuiState,
        tui_action::TuiAction,
        tui_traits::{GetSelectorType, TcWidget},
    },
};

pub(crate) trait SettingsSelector {
    fn handle_keys(&mut self, key_event: KeyEvent) -> Option<TuiAction>;
    fn set_to_active(&mut self);
    fn set_to_inactive(&mut self);
}

#[derive(PartialEq, Eq)]
pub(crate) enum SelectorState {
    Active,
    Inactive,
}

#[derive(PartialEq, Eq)]
pub(crate) enum SelectorType {
    Carousel,
    Color,
    Number,
    FilePath,
}

impl From<&Selector> for SelectorType {
    fn from(selector: &Selector) -> Self {
        match selector {
            Selector::Carousel(_) => SelectorType::Carousel,
            Selector::Color(_) => SelectorType::Color,
            Selector::Number(_) => SelectorType::Number,
            Selector::FilePath(_) => SelectorType::FilePath,
        }
    }
}

pub(crate) enum Selector {
    Carousel(CarouselSelector),
    Color(ColorSelector),
    Number(NumberSelector),
    FilePath(FilePathSelector),
}

impl Selector {
    pub(crate) fn tick(&mut self) {
        if let Selector::Carousel(selector) = self {
            selector.tick();
        }
    }

    fn carousel_options_for(setting: Setting) -> Vec<SelectableItem> {
        let tui_assets = assets();
        match setting {
            Setting::ClockFace => tui_assets
                .clock_faces
                .iter()
                .enumerate()
                .map(|(i, _clock_face)| SelectableItem::ClockFace(i as u16))
                .collect(),
            Setting::ColorTheme => tui_assets
                .color_themes
                .iter()
                .enumerate()
                .map(|(i, _color_theme)| SelectableItem::Theme(i as u16))
                .collect(),
            Setting::ClockFormat => TimeFormat::iter().map(SelectableItem::Format).collect(),
            Setting::Quote => tui_assets
                .quotes
                .iter()
                .enumerate()
                .map(|(i, _quote)| SelectableItem::Quote(Some(i as u16)))
                .chain(std::iter::once(SelectableItem::Quote(None)))
                .collect(),
            _ => unreachable!(
                "Every setting selector should be registered here if they use the carousel selector type."
            ),
        }
    }

    pub fn create_selector_from_setting(
        setting: Setting,
        selector_state: SelectorState,
    ) -> Selector {
        match setting.selector_type() {
            SelectorType::Carousel => Selector::Carousel(CarouselSelector::new(
                selector_state,
                setting,
                Selector::carousel_options_for(setting),
            )),
            SelectorType::Color => Selector::Color(ColorSelector::new(selector_state, setting)),
            SelectorType::Number => Selector::Number(NumberSelector::new(selector_state, setting)),
            SelectorType::FilePath => Selector::FilePath(FilePathSelector::new(setting)),
        }
    }
}

impl SettingsSelector for Selector {
    fn handle_keys(&mut self, key_event: KeyEvent) -> Option<TuiAction> {
        match self {
            Selector::Carousel(selector) => selector.handle_keys(key_event),
            Selector::Color(selector) => selector.handle_keys(key_event),
            Selector::Number(selector) => selector.handle_keys(key_event),
            Selector::FilePath(_) => None,
        }
    }

    fn set_to_active(&mut self) {
        match self {
            Selector::Carousel(selector) => selector.set_to_active(),
            Selector::Color(selector) => selector.set_to_active(),
            Selector::Number(selector) => selector.set_to_active(),
            Selector::FilePath(selector) => selector.set_to_active(),
        }
    }

    fn set_to_inactive(&mut self) {
        match self {
            Selector::Carousel(selector) => selector.set_to_inactive(),
            Selector::Color(selector) => selector.set_to_inactive(),
            Selector::Number(selector) => selector.set_to_inactive(),
            Selector::FilePath(selector) => selector.set_to_inactive(),
        }
    }
}

impl TcWidget<'_> for &Selector {
    fn render(self, area: Rect, buf: &mut Buffer, state: &TuiState) {
        match self {
            Selector::Carousel(selector) => selector.render(area, buf, state),
            Selector::Color(selector) => selector.render(area, buf, state),
            Selector::Number(selector) => selector.render(area, buf, state),
            Selector::FilePath(selector) => selector.render(area, buf, state),
        }
    }
}
