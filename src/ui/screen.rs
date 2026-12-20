use cambium::{SelectionItem, SelectionState};

pub(crate) const SURFACE_BAR_ID: &str = "cleromancy-surfaces";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConsultationScreen {
    #[default]
    Today,
    Journal,
    Sky,
    Chart,
}

impl ConsultationScreen {
    pub const ALL: [Self; 4] = [Self::Today, Self::Journal, Self::Sky, Self::Chart];

    pub fn key(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Journal => "journal",
            Self::Sky => "sky",
            Self::Chart => "chart",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Journal => "Journal",
            Self::Sky => "Sky",
            Self::Chart => "Chart",
        }
    }

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|screen| *screen == self)
            .unwrap_or(0)
    }

    fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    pub(crate) fn panel_id(self) -> String {
        format!("cleromancy-surface-{}", self.key())
    }

    pub(crate) fn tab_dom_id(self) -> String {
        format!("{SURFACE_BAR_ID}-item-{}", self.key())
    }

    pub(crate) fn disabled_reason(self) -> Option<&'static str> {
        match self {
            Self::Sky if !cfg!(feature = "sky-timeline") => {
                Some("The sky surface needs the sky-timeline feature.")
            },
            _ => None,
        }
    }
}

pub(crate) fn surface_tab_state() -> SelectionState {
    SelectionState::single(ConsultationScreen::Today.index())
        .with_label("Surfaces")
        .with_id(SURFACE_BAR_ID)
}

pub(crate) fn surface_tab_items() -> Vec<SelectionItem> {
    ConsultationScreen::ALL
        .iter()
        .map(|screen| {
            let item = SelectionItem::new(screen.label())
                .with_id(screen.key())
                .controls(screen.panel_id());
            match screen.disabled_reason() {
                Some(reason) => item.disabled_because(reason),
                None => item,
            }
        })
        .collect()
}

pub(crate) fn selected_screen(state: &SelectionState) -> ConsultationScreen {
    state
        .selected
        .first()
        .copied()
        .map(ConsultationScreen::from_index)
        .unwrap_or_default()
}

pub(crate) fn select_surface(state: &mut SelectionState, screen: ConsultationScreen) {
    state.selected = vec![screen.index()];
}
