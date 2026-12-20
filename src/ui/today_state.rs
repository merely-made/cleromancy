use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Fold {
    MoreOptions,
    Narration,
    Situation,
    Inferences,
    Reflections,
}

impl Fold {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::MoreOptions => "fold:more-options",
            Self::Narration => "fold:narration",
            Self::Situation => "fold:situation",
            Self::Inferences => "fold:inferences",
            Self::Reflections => "fold:reflections",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::MoreOptions => "More options",
            Self::Narration => "Narration",
            Self::Situation => "Situation",
            Self::Inferences => "Reflection prompts",
            Self::Reflections => "Reflections and recent sessions",
        }
    }

    pub(crate) fn panel_id(self) -> String {
        format!("cleromancy-{}", self.key().replace(':', "-"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TodayLayout {
    Ask,
    Reading,
    Beside,
}

impl TodayLayout {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Reading => "reading",
            Self::Beside => "beside",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TodayState {
    pub(crate) editing: bool,
    pub(crate) keep_form_beside: bool,
    pub(crate) table: super::table::TableState,
    open: BTreeSet<Fold>,
}

impl TodayState {
    pub(crate) fn is_open(&self, fold: Fold) -> bool {
        self.open.contains(&fold)
    }

    pub(crate) fn toggle(&mut self, fold: Fold) {
        if !self.open.remove(&fold) {
            self.open.insert(fold);
        }
    }

    pub(crate) fn change_session(&mut self) {
        self.table.clear();
        self.open.remove(&Fold::Narration);
        self.open.remove(&Fold::Inferences);
    }

    pub(crate) fn layout(&self, has_reading: bool) -> TodayLayout {
        if self.keep_form_beside {
            TodayLayout::Beside
        } else if has_reading && !self.editing {
            TodayLayout::Reading
        } else {
            TodayLayout::Ask
        }
    }
}

impl super::ConsultationUi {
    pub(crate) fn toggle_fold(&mut self, fold: Fold) {
        self.today.toggle(fold);
        if self.today.is_open(fold) && matches!(fold, Fold::Narration | Fold::Inferences) {
            self.show_spread();
        }
    }

    pub(crate) fn today_layout(&self) -> TodayLayout {
        self.today.layout(self.detail.is_some())
    }

    pub(crate) fn begin_new_reading(&mut self) {
        self.today.editing = true;
        self.question = cambium::TextInput::default();
        self.context_select.selected = 0;
        self.error = None;
    }

    pub(crate) fn edit_reading(&mut self) {
        self.today.editing = true;
    }

    pub(crate) fn return_to_reading(&mut self) {
        self.today.editing = false;
    }

    pub fn keep_form_beside(&self) -> bool {
        self.today.keep_form_beside
    }

    pub fn set_keep_form_beside(&mut self, keep: bool) {
        self.today.keep_form_beside = keep;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_start_closed_and_toggle() {
        let mut state = TodayState::default();
        assert!(!state.is_open(Fold::Narration));
        state.toggle(Fold::Narration);
        assert!(state.is_open(Fold::Narration));
        state.toggle(Fold::Narration);
        assert!(!state.is_open(Fold::Narration));
    }

    #[test]
    fn layout_follows_reading_editing_and_setting() {
        let mut state = TodayState::default();
        assert_eq!(state.layout(false), TodayLayout::Ask);
        assert_eq!(state.layout(true), TodayLayout::Reading);
        state.editing = true;
        assert_eq!(state.layout(true), TodayLayout::Ask);
        state.keep_form_beside = true;
        assert_eq!(state.layout(false), TodayLayout::Beside);
        assert_eq!(state.layout(true), TodayLayout::Beside);
    }
}
