// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Today's Ask/Reading states and folds, set idempotently so a scenario
//! never closes a section it meant to open.

use super::*;
use crate::ui::today_state::Fold;

const FOLDS: [Fold; 5] = [
    Fold::MoreOptions,
    Fold::Narration,
    Fold::Situation,
    Fold::Inferences,
    Fold::Reflections,
];

impl ScenarioDriver<'_, '_> {
    /// `Some` when `line` is one of these steps.
    pub(super) fn today_step(&mut self, line: &str) -> Option<Result<(), String>> {
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        let result = match verb {
            // open-fold NAME, NAME as in `fold:NAME`.
            "open-fold" => match FOLDS.iter().find(|f| f.key() == format!("fold:{rest}")) {
                Some(&fold) => {
                    self.ctx.runner.update(|state| {
                        let ui = &mut state.consultation;
                        if !ui.today.is_open(fold) {
                            ui.toggle_fold(fold);
                        }
                    });
                    Ok(())
                },
                None => Err(format!("unknown fold {rest}")),
            },
            "show-ask" => {
                self.ctx
                    .runner
                    .update(|state| state.consultation.edit_reading());
                Ok(())
            },
            "show-reading" => {
                self.ctx
                    .runner
                    .update(|state| state.consultation.return_to_reading());
                Ok(())
            },
            _ => return None,
        };
        Some(result)
    }
}
