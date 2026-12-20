#[cfg(feature = "analytic-ephemeris")]
use crate::AstrologyCalculationDraft;
use crate::{
    AstrologyChartDraft, ContextDraft, DerivedSelection, SelectionMode, SpreadTemplateDraft,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsultationContext {
    Existing(String),
    New(ContextDraft),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ConsultationLayout {
    #[default]
    Single,
    ThreeCard,
    Authored(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConsultationAction {
    ReflectNatal {
        id: String,
        body: String,
    },
    RefreshBirthFacts,
    CreateSubject {
        label: String,
    },
    SaveBirthFacts {
        facts: dramatis::birth::BirthFacts,
    },
    CreateNatal {
        resource: dramatis::resources::ResourceRef,
        question: String,
        fold: crate::natal::FoldChoice,
        houses: Option<crate::natal_cap::HouseChoice>,
        orientation: Option<crate::natal_cap::OrientationSnapshot>,
        aspects: Option<crate::natal_aspects::AspectRules>,
    },
    CreateNatalV2 {
        resource: dramatis::resources::ResourceRef,
        question: String,
        basis: crate::civil_time::CivilTimeBasis,
        fold: crate::natal::FoldChoice,
        settings: crate::chart_settings::ChartSettings,
        orientation: Option<crate::natal_cap::OrientationSnapshot>,
    },
    SaveChartSettings {
        settings: crate::chart_settings::ChartSettings,
    },
    CreateTransits {
        natal_facet: String,
        natal_id: String,
        settings: crate::timing::transits::TransitSettings,
        form: crate::timing::transits::TransitForm,
    },
    CreateProgressions {
        natal_facet: String,
        natal_id: String,
        settings: crate::timing::progressions::ProgressionSettings,
        target_unix_milliseconds: i64,
    },
    CreateReturn {
        natal_facet: String,
        natal_id: String,
        settings: crate::timing::returns::ReturnSettings,
        around_unix_milliseconds: i64,
    },
    CreateSynastry {
        first: (String, String),
        second: (String, String),
        settings: crate::timing::synastry::SynastrySettings,
    },
    CreateComposite {
        first: (String, String),
        second: (String, String),
        settings: crate::timing::composite::CompositeSettings,
    },

    OpenNeighborhood {
        session_id: String,
        position: String,
    },
    SaveNeighborhood {
        view: crate::ambient::AmbientView,
    },
    ExamineNeighbor {
        session_id: String,
        position: String,
        item_id: String,
        keep: bool,
    },
    ReadGrantedContext {
        domain: String,
    },
    ClearGrantedContext,
    InstallTarotDecks,
    InstallSixSidedDie,
    GenerateInference {
        session_id: String,
        model: bool,
    },
    KeepInference {
        session_id: String,
        digest: String,
    },
    Read {
        context: ConsultationContext,
        field_digest: String,
        mode: SelectionMode,
        derivation: Option<DerivedSelection>,
        layout: ConsultationLayout,
        astrology_facts_digest: Option<String>,
        situation: crate::situation::SituationPreferences,
    },
    SaveSpreadTemplate {
        draft: SpreadTemplateDraft,
    },
    SaveAstrologyChart {
        draft: AstrologyChartDraft,
    },
    #[cfg(feature = "analytic-ephemeris")]
    CalculateAstrologyChart {
        draft: AstrologyCalculationDraft,
    },
    SaveReflection {
        session_id: String,
        body: String,
    },
    SelectSession {
        session_id: String,
    },
    CompareSessions {
        left_session_id: String,
        right_session_id: String,
    },
}
