// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Cleromancy's retained local consultation surface.
//!
//! This module owns view state and Cambium rendering only. The worker sends
//! product transformations and shared lifecycle actions through the admitted
//! resident transaction boundary away from the window thread.

mod action;
mod ambient_state;
mod card_art;
mod chart_settings_state;
mod chart_state;
mod compare_state;
mod journal_state;
mod natal_state;
pub mod native;
mod ontology;
mod progression_state;
pub(crate) mod resident;
mod return_state;
pub(crate) mod scenario;
mod screen;
mod sky_state;
mod state;
pub mod table;
mod timing_actions;
mod today_state;
mod transit_state;
mod view;
mod weather;
pub(crate) mod worker;

pub use action::{ConsultationAction, ConsultationContext, ConsultationLayout};
pub use screen::ConsultationScreen;
pub use state::{ConsultationStatus, ConsultationUi};
pub use view::{ConsultationView, consultation_view};

mod chart_input;
