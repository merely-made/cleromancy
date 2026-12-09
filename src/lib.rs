// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Context-qualified deterministic and cleromantic readings over a Mere graph.

#[cfg(all(
    not(feature = "portable-core"),
    feature = "legacy-receipts",
    feature = "graphshell-admission",
    not(target_arch = "wasm32")
))]
mod admitted;
pub mod ambient;
#[cfg(not(feature = "portable-core"))]
pub mod ambient_scene;
#[cfg(not(feature = "portable-core"))]
pub mod app;
pub mod aspects_v2;
pub mod astrology;
pub mod cards;
pub mod chart;
pub mod chart_settings;
pub mod civil_time;
pub mod composer;
pub mod concurrence;
pub mod consultation;
pub mod content;
pub mod context;
pub mod enrichment;
#[cfg(all(not(feature = "portable-core"), feature = "analytic-ephemeris"))]
pub mod ephemeris;
pub mod field;
#[cfg(not(feature = "portable-core"))]
pub mod granted_ambient;
pub mod host;
pub mod inference;
pub mod intents;
pub mod moirai;
pub mod narrative;
pub mod natal;
pub mod natal_aspects;
pub mod natal_cap;
pub mod natal_houses;
pub mod natal_v2;
#[cfg(not(feature = "portable-core"))]
mod projection;
pub mod reading;
pub mod reading_scene;
pub mod recompute;
pub mod servitors;
pub mod session;
pub mod situation;
pub mod sky;
pub mod spread;
pub mod spread_relation;
#[cfg(all(
    not(feature = "portable-core"),
    feature = "personal-sync",
    not(target_arch = "wasm32")
))]
pub mod sync;
#[cfg(all(
    not(feature = "portable-core"),
    feature = "personal-sync",
    feature = "legacy-receipts",
    not(target_arch = "wasm32")
))]
pub mod sync_settings;
pub mod tarot;
pub mod timing;
#[cfg(not(feature = "portable-core"))]
pub mod ui;

#[cfg(all(
    not(feature = "portable-core"),
    feature = "legacy-receipts",
    feature = "graphshell-admission",
    feature = "personal-sync",
    not(target_arch = "wasm32")
))]
pub use admitted::CleromancyResidentOpenError;
#[cfg(all(
    not(feature = "portable-core"),
    feature = "legacy-receipts",
    feature = "graphshell-admission",
    not(target_arch = "wasm32")
))]
pub use admitted::{CleromancySessionAuthority, CleromancySessionEndpoint};
#[cfg(not(feature = "portable-core"))]
pub use app::{AppError, CleromancyApp};
pub use astrology::{
    ASTROLOGY_CHART_SCHEMA, ASTROLOGY_FACTS_ALGORITHM, ASTROLOGY_FACTS_SCHEMA, AspectKind,
    AstrologyAdapter, AstrologyAspect, AstrologyChart, AstrologyError, AstrologyFacts,
    AstrologyMoment, AstrologyPlacement, AstrologyPosition, ZodiacSign, calculate_with_adapter,
};
pub use composer::{ComposerError, FIELD_COMPOSER_SCHEMA, FieldComposer};
pub use concurrence::{
    ASTROLOGY_FACTS_ROLE, CONCURRENCE_SCHEMA, Concurrence, ConcurrenceError, ConcurrenceMember,
    READING_SESSION_ROLE,
};
pub use consultation::{
    AstrologyCalculationDraft, AstrologyChartDraft, Consultation, ConsultationCatalog,
    ConsultationDetail, ConsultationError, ContextDraft, JOURNAL_PAGE_SIZE, JournalDateRange,
    JournalPage, MANUAL_CONTEXT_SCHEMA, ReceiptComparison, ReceiptComparisonEntry,
    SpreadTemplateDraft, StoredAstrologyChart, filter_journal_summaries, format_relative_date,
    journal_page,
};
pub use context::ContextSnapshot;
pub use enrichment::{
    EnrichmentMatch, EnrichmentReport, EnrichmentSource, EnrichmentValue, ExternalProjection,
    SealedEnrichment,
};
#[cfg(all(not(feature = "portable-core"), feature = "analytic-ephemeris"))]
pub use ephemeris::{
    ANALYTIC_EPHEMERIS_ALGORITHM, AnalyticEphemerisAdapter, AnalyticEphemerisError, TURQUET_VERSION,
};
pub use field::{
    CONTEXTUAL_WEIGHT_RULE, Candidate, EXTERNAL_TERM_WEIGHT_RULE, Field, UNIFORM_DIE_RULE,
    UNIFORM_RULE,
};
pub use host::{
    ASTROLOGY_CHART_FACET, ASTROLOGY_FACTS_FACET, CONCURRENCE_FACET, CleromancyHost, HostError,
    SKY_DAY_FACTS_FACET, SKY_INTERPRETATION_FACET, SPREAD_FACET, SPREAD_TEMPLATE_FACET,
    SessionSummary, SummaryPlacement, summarize,
};
pub use intents::{
    AstrologyReadingConcurrenceIntentPayload, COMPOSE_READING_INTENT, COMPOSE_READING_SCHEMA,
    COMPOSE_READING_SCOPE, CREATE_CONCURRENCE_INTENT, CREATE_CONCURRENCE_SCHEMA,
    CREATE_CONCURRENCE_SCOPE, CompositionLayout, FieldSelection, IntentLimits, READ_INTENT,
    READ_SCHEMA, READ_SCOPE, ROLL_INTENT, ROLL_SCHEMA, ROLL_SCOPE, ReadingCompositionIntentPayload,
    ReadingIntentPayload, RollIntentPayload, SELECT_INTENT, SELECT_SCHEMA, SELECT_SCOPE,
    THREE_CARD_SPREAD_INTENT, THREE_CARD_SPREAD_INTENT_SCHEMA, THREE_CARD_SPREAD_SCOPE,
    ThreeCardSpreadIntentPayload,
};
pub use reading::{
    DERIVED_SELECTION_ALGORITHM, DERIVED_SELECTION_SCHEMA, DeckDraw, DeckShuffle, DerivedSelection,
    EXTERNAL_QUALIFICATION_ALGORITHM, EnrichmentQualification, Orientation, Reading, ReadingEngine,
    ReadingError, Receipt, ReplayDeck, SHUFFLE_ALGORITHM, SHUFFLE_SCHEMA, SHUFFLED_RECEIPT_SCHEMA,
    SelectionMode, ShuffleSource, ShuffledCard,
};
pub use servitor;
pub use servitors::{ServitorAccess, ServitorAccessError};
pub use session::{
    READING_SESSION_SCHEMA, REFLECTION_SCHEMA, ReadingPlacement, ReadingSession, Reflection,
    SessionError,
};
#[cfg(feature = "sky-timeline")]
pub use sky::turquet::{TurquetSkyError, analytical_local_sky_day, analytical_sky_day};
pub use sky::{
    SKY_DAY_FACTS_SCHEMA, SKY_INTERPRETATION_SCHEMA, SKY_RULE_PACK_SCHEMA, SkyDayFacts,
    SkyEarthOrientationApproximation, SkyEarthOrientationPolicy, SkyError, SkyFact, SkyFactKind,
    SkyInterpretation, SkyNumericalPolicy, SkyProvenance, SkyRule, SkyRulePack, SkySearchControls,
    SkyTtInterval, SkyTwilightMeasurement, SkyTwilightPolicy, UtcCivilDay, Wgs84Observer,
    interpret_sky_day,
};
pub use spread::{
    SPREAD_SCHEMA, SPREAD_TEMPLATE_SCHEMA, Spread, SpreadError, SpreadPosition, SpreadRelation,
    SpreadTemplate, THREE_CARD_SPREAD_SCHEMA, ThreeCardPlacement, ThreeCardPosition,
    ThreeCardRelation, ThreeCardSpread,
};
#[cfg(all(
    not(feature = "portable-core"),
    feature = "personal-sync",
    not(target_arch = "wasm32")
))]
pub use sync::{
    CleromancySyncBatch, CleromancySyncError, CleromancySyncImport, CleromancySyncSelection,
    CleromancySyncSelectionParseError, SYNC_BATCH_SCHEMA, export_sync_batch,
    import_sync_projection,
};
#[cfg(all(
    not(feature = "portable-core"),
    feature = "personal-sync",
    feature = "legacy-receipts",
    not(target_arch = "wasm32")
))]
pub use sync_settings::{
    CLEROMANCY_SYNC_SETTINGS_FILENAME, CLEROMANCY_SYNC_SETTINGS_SCHEMA, CleromancySyncSettings,
    CleromancySyncSettingsError, sync_settings_path,
};
pub use tarot::{TarotPack, TarotQualification};
#[cfg(not(feature = "portable-core"))]
pub use ui::{
    ConsultationAction, ConsultationContext, ConsultationLayout, ConsultationScreen,
    ConsultationStatus, ConsultationUi, ConsultationView, consultation_view,
};

// pandect's graph-generic types over this crate's graph, one alias each (engine split D244).
#[cfg(all(
    not(feature = "portable-core"),
    any(
        feature = "personal-sync",
        all(feature = "legacy-receipts", feature = "graphshell-admission")
    ),
    not(target_arch = "wasm32")
))]
pub(crate) type SyncProjection = pandect::personal_sync::SyncProjection<kernel::graph::Graph>;

/// Stable fixture used by the A0 executable and integration receipts.
pub fn a0_fixture() -> (ContextSnapshot, Field) {
    let context = ContextSnapshot::new("A threshold", "cleromancy.fixture-context/v1")
        .with_fact("question", "What deserves attention at this threshold?")
        .with_fact("season", "late summer")
        .with_tags(["change", "structure", "reflection"]);
    let field = Field::new(
        "cleromancy.fixture-system/v1",
        CONTEXTUAL_WEIGHT_RULE,
        [
            Candidate::new(
                "threshold",
                "Attend to the threshold",
                "Notice what has already changed before deciding what should change next.",
            )
            .with_tags(["change", "reflection"])
            .with_base_weight(2),
            Candidate::new(
                "measure",
                "Measure the structure",
                "Name the constraint that is doing useful work and the one that has become habit.",
            )
            .with_tags(["structure", "reflection"])
            .with_base_weight(1),
            Candidate::new(
                "wander",
                "Permit an unplanned move",
                "Leave one part of the next step deliberately unspecified.",
            )
            .with_tags(["change", "play"])
            .with_base_weight(1),
        ],
    );
    (context, field)
}

/// A0's context plus explicit browsing terms used by the cross-process A1
/// Turnstone receipt. They remain ordinary disclosed context, not hidden
/// personalization.
pub fn a1_fixture() -> (ContextSnapshot, Field) {
    let (context, field) = a0_fixture();
    (
        context.with_fact(
            "recent_graph",
            "Field notes, a radio map, and a harmony map",
        ),
        field,
    )
}

/// A1's disclosed browsing context plus candidate tags which explicitly opt
/// into the A2 external-term qualifier.
pub fn a2_fixture() -> (ContextSnapshot, Field) {
    let (context, mut field) = a1_fixture();
    field.rules = EXTERNAL_TERM_WEIGHT_RULE.to_string();
    field.candidates[1]
        .tags
        .extend(["field", "harmony", "notes", "radio"].map(str::to_string));
    (context, field)
}
