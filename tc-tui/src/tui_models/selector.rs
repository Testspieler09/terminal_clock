use ratatui::{
    crossterm::event::KeyEvent,
    prelude::{Buffer, Rect},
};
use strum::IntoEnumIterator;
use tc_models::clock::TimeFormat;

use crate::{
    assets,
    components::{
        carousel_selector::CarouselSelector, color_input_field::ColorSelector,
        number_input::NumberSelector,
    },
    tui_models::{
        selectable_item::SelectableItem,
        settings::Setting,
        tui::TuiState,
        tui_action::TuiAction,
        tui_error::{UpdateError, UpdateResult},
        tui_traits::{GetSelectorType, TcWidget},
    },
};

pub(crate) trait SettingsSelector {
    fn handle_keys(&mut self, key_event: KeyEvent) -> Option<TuiAction>;
    fn set_to_active(&mut self);
    fn set_to_inactive(&mut self);
    #[expect(dead_code, reason = "Currently no selector uses the disabled state")]
    fn set_to_disabled(&mut self);
    #[expect(
        dead_code,
        reason = "Currently some settingsselector are only aesthetic and will not update the underlying value."
    )]
    fn update_current_selection(&mut self, selection: SelectableItem) -> UpdateResult<()>;
}

#[derive(PartialEq, Eq)]
pub(crate) enum SelectorState {
    Active,
    Inactive,
    #[expect(dead_code, reason = "Currently no selector uses the disabled state")]
    Disabled,
}

#[derive(PartialEq, Eq)]
pub(crate) enum SelectorType {
    Carousel,
    Color,
    Number,
}

impl From<&Selector> for SelectorType {
    fn from(selector: &Selector) -> Self {
        match selector {
            Selector::Carousel(_) => SelectorType::Carousel,
            Selector::Color(_) => SelectorType::Color,
            Selector::Number(_) => SelectorType::Number,
        }
    }
}

pub(crate) enum Selector {
    Carousel(CarouselSelector),
    Color(ColorSelector),
    Number(NumberSelector),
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
        }
    }
}

impl SettingsSelector for Selector {
    fn handle_keys(&mut self, key_event: KeyEvent) -> Option<TuiAction> {
        match self {
            Selector::Carousel(selector) => selector.handle_keys(key_event),
            Selector::Color(selector) => selector.handle_keys(key_event),
            Selector::Number(selector) => selector.handle_keys(key_event),
        }
    }

    fn set_to_active(&mut self) {
        match self {
            Selector::Carousel(selector) => selector.set_to_active(),
            Selector::Color(selector) => selector.set_to_active(),
            Selector::Number(selector) => selector.set_to_active(),
        }
    }

    fn set_to_inactive(&mut self) {
        match self {
            Selector::Carousel(selector) => selector.set_to_inactive(),
            Selector::Color(selector) => selector.set_to_inactive(),
            Selector::Number(selector) => selector.set_to_inactive(),
        }
    }

    fn set_to_disabled(&mut self) {
        match self {
            Selector::Carousel(selector) => selector.set_to_disabled(),
            Selector::Color(selector) => selector.set_to_disabled(),
            Selector::Number(selector) => selector.set_to_disabled(),
        }
    }

    fn update_current_selection(&mut self, selection: SelectableItem) -> Result<(), UpdateError> {
        match self {
            Selector::Carousel(carousel_selector) => {
                carousel_selector.update_current_selection(selection)
            }
            Selector::Color(color_selector) => color_selector.update_current_selection(selection),
            Selector::Number(number_selector) => {
                number_selector.update_current_selection(selection)
            }
        }
    }
}

impl TcWidget<'_> for &Selector {
    fn render(self, area: Rect, buf: &mut Buffer, state: &TuiState) {
        match self {
            Selector::Carousel(selector) => selector.render(area, buf, state),
            Selector::Color(selector) => selector.render(area, buf, state),
            Selector::Number(selector) => selector.render(area, buf, state),
        }
    }
}
