// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A sealed second-edition natal reading.

use cambium::{button, el};

use super::super::natal::time_label;
use super::super::settings::{degrees, point_name};
use super::form::utc_label;
use super::{provenance_sentence, reflection_block, signed_degrees};
use crate::aspects_v2::{AspectPhase, AspectReceiptV2, ParallelKind};
use crate::chart::{ChartOutcome, ExactChart, PointPosition};
use crate::natal_houses::HouseOutcome;
use crate::natal_v2::NatalReadingV2;
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, short_digest};

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

fn section(key: &str, children: Vec<ConsultationView>) -> ConsultationView {
    Box::new(
        el("section", children)
            .attr("class", key.to_string())
            .attr("data-key", key.to_string()),
    )
}

/// `Leo 12.345°`.
fn zodiac_position(longitude_microdegrees: u32) -> String {
    format!(
        "{:?} {:.3}°",
        crate::chart::sign_of(longitude_microdegrees),
        f64::from(longitude_microdegrees % 30_000_000) / 1e6
    )
}

fn chart_order(points: &[PointPosition]) -> Vec<&PointPosition> {
    let mut ordered = points.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|point| crate::chart::points::listing_rank(&point.id));
    ordered
}

fn narration(reading: &NatalReadingV2, chart: &ExactChart) -> String {
    let scales = &chart.scales;
    let omitted = chart
        .omitted
        .iter()
        .map(|point| format!(" {} is left out: {}.", point_name(&point.id), point.reason))
        .collect::<String>();
    format!(
        "I resolved the saved civil birth time to {}: {}. Terrestrial time ran {:.3} s ahead of universal time ({}). {}. Turquet places {} points in the {} zodiac under the settings {}. {}{} {}",
        utc_label(&chart.instant.utc),
        provenance_sentence(&chart.instant),
        scales.tt_minus_ut_microseconds as f64 / 1e6,
        scales.model,
        scales.ut1_basis.trim_end_matches('.'),
        chart.points.len(),
        if chart.zodiac.ayanamsa_microdegrees.is_some() {
            "sidereal"
        } else {
            "tropical"
        },
        reading.settings.label,
        crate::chart::zodiac::describe(&chart.zodiac),
        omitted,
        crate::content::natal_v2_pack().intro,
    )
}

fn receipt(reading: &NatalReadingV2, chart: &ExactChart) -> String {
    let polar = chart.scales.polar_motion.map_or(String::new(), |m| {
        format!(
            " Polar motion x {:+.6}″, y {:+.6}″.",
            m.x_microarcseconds as f64 / 1e6,
            m.y_microarcseconds as f64 / 1e6
        )
    });
    format!(
        "Birth resource {} at revision {}; calendar {}; repeated-time choice {:?}; UT1 − UTC {:+.6} s.{} Chart {} by {}, {}. Zodiac model {}. Settings {} · {}. Prompts {} · {}.",
        reading.birth.resource.id,
        reading.birth.resource.revision,
        chart.instant.calendar,
        reading.fold,
        chart.scales.ut1_minus_utc_microseconds as f64 / 1e6,
        polar,
        reading.chart.method,
        reading.chart.supplier,
        reading.chart.schema,
        chart.zodiac.model,
        reading.settings.label,
        short_digest(&reading.settings.digest()),
        reading.prompts.edition,
        short_digest(&reading.prompts.edition_digest),
    )
}

fn placements(chart: &ExactChart, details: bool) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h3", "Placements"))];
    for point in chart_order(&chart.points) {
        let house = point
            .house
            .map_or(String::new(), |h| format!(" · house {h}"));
        let motion = match (point.motion, point.speed_microdegrees_per_day) {
            (Some(class), Some(speed)) => {
                format!(" · {}, {:+.4}° a day", class.label(), speed as f64 / 1e6)
            },
            _ => String::new(),
        };
        let mut line = format!(
            "{} in {}{house}{motion} · declination {}°",
            point_name(&point.id),
            zodiac_position(point.longitude_microdegrees),
            signed_degrees(point.declination_microdegrees),
        );
        if details {
            line.push_str(&format!(
                " · ecliptic latitude {}° · {} · {}",
                signed_degrees(point.latitude_microdegrees),
                point.model,
                point.frame
            ));
        }
        views.push(p(line));
    }
    views
}

fn houses(chart: &ExactChart, details: bool) -> Vec<ConsultationView> {
    let receipt = &chart.houses;
    let Some(requested) = receipt.requested else {
        return vec![p(
            "No house system was chosen for this reading, so it has no houses or ascendant.".into(),
        )];
    };
    let used = receipt.used.unwrap_or(requested);
    let mut views: Vec<ConsultationView> = vec![Box::new(el(
        "h3",
        format!("{} houses and ascendant", used.label()),
    ))];
    if receipt.fallback_applied {
        views.push(p(format!(
            "{} could not be drawn here ({}), so these are {} houses, as the settings allow.",
            requested.label(),
            receipt
                .fallback_reason
                .as_deref()
                .unwrap_or("no reason recorded"),
            used.label()
        )));
    }
    match &receipt.outcome {
        HouseOutcome::Unavailable { reason } => views.push(p(reason.clone())),
        HouseOutcome::Calculated {
            ascendant_microdegrees,
            midheaven_microdegrees,
            cusps_microdegrees,
            ..
        } => {
            views.push(p(format!(
                "Ascendant (rising sign) {}. Midheaven {}.",
                zodiac_position(*ascendant_microdegrees),
                zodiac_position(*midheaven_microdegrees)
            )));
            let cusps = cusps_microdegrees
                .iter()
                .enumerate()
                .map(|(i, cusp)| format!("{} {}", i + 1, zodiac_position(*cusp)))
                .collect::<Vec<_>>()
                .join("; ");
            views.push(p(format!("Cusps: {cusps}.")));
        },
    }
    if details {
        views.push(p(format!(
            "{} {} House model {}.",
            receipt.earth_rotation,
            receipt.membership,
            receipt.model.as_deref().unwrap_or("not used")
        )));
    }
    views
}

pub(in crate::ui::view::chart) fn phase_label(phase: AspectPhase) -> &'static str {
    match phase {
        AspectPhase::Applying => "applying",
        AspectPhase::Separating => "separating",
        AspectPhase::Exact => "exact",
        AspectPhase::Indeterminate => "phase unknown",
    }
}

fn aspects(receipt: &AspectReceiptV2, details: bool) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h3", "Aspects"))];
    if receipt.hits.is_empty() {
        views.push(p("No pairs meet these aspect rules.".into()));
    }
    for hit in &receipt.hits {
        views.push(p(format!(
            "{} {} {}: {}° from exact {}°, allowed {}°, {}.",
            point_name(&hit.first),
            hit.aspect,
            point_name(&hit.second),
            degrees(hit.deviation_microdegrees),
            degrees(hit.exact_microdegrees),
            degrees(hit.allowed_microdegrees),
            phase_label(hit.phase)
        )));
    }
    for hit in &receipt.parallels {
        let kind = match hit.kind {
            ParallelKind::Parallel => "parallel",
            ParallelKind::Contraparallel => "contraparallel",
        };
        views.push(p(format!(
            "{} {kind} {}: declinations {}° apart.",
            point_name(&hit.first),
            point_name(&hit.second),
            degrees(hit.deviation_microdegrees)
        )));
    }
    if details {
        views.push(p(format!(
            "Aspect method {}; schema {}.",
            receipt.method, receipt.schema
        )));
    }
    views
}

pub(in crate::ui::view::chart) fn reading_view(
    ui: &ConsultationUi,
    reading: &NatalReadingV2,
) -> Vec<ConsultationView> {
    let details = ui.natal.details;
    let f = &reading.birth.facts;
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el(
            "h3",
            format!("Natal reading for {}", reading.subject_label),
        )),
        p(reading.question.clone()),
        p(format!(
            "Birth date {}-{:02}-{:02}; civil time {}; timezone {}; source {}.{} Second edition.",
            f.date.year,
            f.date.month,
            f.date.day,
            time_label(&f.time),
            f.timezone.as_deref().unwrap_or("unspecified"),
            f.source.label,
            super::super::natal::place_search::place_sentence(f)
        )),
    ];
    match &reading.chart.outcome {
        ChartOutcome::Unavailable { reason } => {
            views.push(Box::new(
                el("p", reason.clone()).attr("data-key", "natal-v2-narration"),
            ));
        },
        ChartOutcome::Exact(chart) => {
            views.push(Box::new(
                el("p", narration(reading, chart))
                    .attr("class", "natal-narration")
                    .attr("data-key", "natal-v2-narration"),
            ));
            views.push(Box::new(
                button(
                    if details {
                        "Hide calculation details"
                    } else {
                        "Show calculation details"
                    },
                    |ui: &mut ConsultationUi, _| ui.natal.details = !ui.natal.details,
                )
                .attr("data-key", "natal-v2-details"),
            ));
            // One receipt slot stays mounted so toggling cannot shift the
            // nodes after it into different roles.
            views.push(Box::new(
                el(
                    "p",
                    if details {
                        receipt(reading, chart)
                    } else {
                        String::new()
                    },
                )
                .attr("data-key", "natal-v2-receipt"),
            ));
            views.push(section("natal-v2-placements", placements(chart, details)));
            views.push(section("natal-v2-houses", houses(chart, details)));
            if let Some(receipt) = &reading.aspects {
                views.push(section("natal-v2-aspects", aspects(receipt, details)));
            }
            if let Some(receipt) = &reading.stars {
                views.push(section(
                    "natal-v2-stars",
                    super::stars_view::stars(receipt, details),
                ));
            }
            views.extend(super::super::progressions::timing_blocks(
                ui,
                crate::natal_v2::NATAL_V2_FACET,
                &reading.id,
                super::super::transits::birthplace(&reading.birth.facts),
            ));
        },
        ChartOutcome::Window(chart) => {
            views.extend(super::window_view::window_reading(reading, chart, details));
            // An approximate birth is read from its stated time.
            if chart.stated.is_some() {
                views.extend(super::super::progressions::timing_blocks(
                    ui,
                    crate::natal_v2::NATAL_V2_FACET,
                    &reading.id,
                    super::super::transits::birthplace(&reading.birth.facts),
                ));
            } else {
                // Without a time only a solar return, as a span, means anything.
                views.push(super::super::returns::returns_block(
                    ui,
                    crate::natal_v2::NATAL_V2_FACET,
                    &reading.id,
                ));
            }
        },
    }
    if !matches!(reading.chart.outcome, ChartOutcome::Unavailable { .. }) {
        views.push(super::super::compare::compare_block(ui, reading));
    }
    for prompt in &reading.prompts.prompts {
        views.push(Box::new(el("h4", prompt.title.clone())));
        views.push(p(prompt.text.clone()));
    }
    views.extend(reflection_block(ui, &reading.id, &reading.question));
    views
}
