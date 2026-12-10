// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Scenario steps for the second-edition chart surfaces: text the controls
//! cannot type, and selections by catalog position rather than by record id.

use super::*;
use crate::ui::state::ConsultationUi;

/// The form field a scenario may fill, by its scenario name.
fn field<'a>(ui: &'a mut ConsultationUi, name: &str) -> Option<&'a mut cambium::TextInput> {
    Some(match name {
        "name" => &mut ui.natal.name,
        "date" => &mut ui.natal.date,
        "time" => &mut ui.natal.time,
        "zone" => &mut ui.natal.zone,
        "place" => &mut ui.natal.place,
        "latitude" => &mut ui.natal.latitude,
        "longitude" => &mut ui.natal.longitude,
        "source" => &mut ui.natal.source,
        "question" => &mut ui.natal.question,
        "place-search" => &mut ui.natal.place_search,
        "reflection" => &mut ui.natal.reflection,
        "transit-at" => &mut ui.transits.at,
        "transit-start" => &mut ui.transits.start,
        "transit-days" => &mut ui.transits.days,
        "progression-target" => &mut ui.progressions.target,
        "return-around" => &mut ui.returns.around,
        "settings-label" => &mut ui.chart_settings.label,
        "star-add" => &mut ui.chart_settings.star_add,
        "ayanamsa-epoch" => &mut ui.chart_settings.ayanamsa_epoch,
        "ayanamsa-value" => &mut ui.chart_settings.ayanamsa_value,
        _ => return None,
    })
}

/// The nth second-edition reading's id, oldest first.
fn v2_id(ui: &ConsultationUi, index: &str) -> Result<String, String> {
    let index: usize = index
        .parse()
        .map_err(|_| format!("{index:?} is not an index"))?;
    let mut readings: Vec<_> = ui.catalog.natal_v2_readings.iter().collect();
    readings.sort_by_key(|r| (r.created_at_ms, r.id.clone()));
    readings
        .get(index)
        .map(|r| r.id.clone())
        .ok_or_else(|| format!("no second-edition reading {index}"))
}

impl ScenarioDriver<'_, '_> {
    /// `Some` when `line` is one of these steps.
    pub(super) fn astrology_step(&mut self, line: &str) -> Option<Result<(), String>> {
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        let result = match verb {
            // astro-set FIELD TEXT (TEXT may be empty)
            "astro-set" => {
                let (name, text) = rest.split_once(' ').unwrap_or((rest, ""));
                let mut missing = false;
                self.ctx
                    .runner
                    .update(|s| match field(&mut s.consultation, name) {
                        Some(input) => *input = cambium::TextInput::new(text),
                        None => missing = true,
                    });
                if missing {
                    Err(format!("no scenario field {name:?}"))
                } else {
                    Ok(())
                }
            },
            // astro-select N: open the Nth second-edition reading, oldest first
            "astro-select" => v2_id(&self.ctx.runner.state().consultation, rest).map(|id| {
                self.ctx
                    .runner
                    .update(|s| s.consultation.natal.selected = Some(id));
            }),
            // astro-compare N M: compare reading N with reading M
            "astro-compare" => {
                let ui = &self.ctx.runner.state().consultation;
                let (from, with) = rest.split_once(' ').unwrap_or((rest, ""));
                v2_id(ui, from)
                    .and_then(|from| Ok((from, v2_id(ui, with)?)))
                    .map(|pair| {
                        self.ctx.runner.update(|s| {
                            s.consultation.natal.selected = Some(pair.0.clone());
                            s.consultation.compare.pair = Some(pair);
                        });
                    })
            },
            // astro-pick-birth YYYY-MM-DD: choose the birth revision on that date
            "astro-pick-birth" => {
                let ui = &self.ctx.runner.state().consultation;
                let index = ui.natal.birth_catalog.as_ref().and_then(|c| {
                    c.births.iter().position(|b| {
                        let d = &b.facts.date;
                        format!("{:04}-{:02}-{:02}", d.year, d.month, d.day) == rest
                    })
                });
                match index {
                    Some(index) => {
                        self.ctx.runner.update(|s| {
                            let ui = &mut s.consultation;
                            ui.natal.birth_revision = index;
                            ui.natal.offer_remembered(&ui.catalog.civil_time_bases);
                        });
                        Ok(())
                    },
                    None => Err(format!("no birth revision on {rest}")),
                }
            },
            // astro-reveal CLASS [ATTR VALUE]: the first CLASS whose ATTR holds VALUE
            "astro-reveal" => {
                let mut parts = rest.splitn(3, ' ');
                let class = parts.next().unwrap_or_default();
                let mut selector = taproot::Selector::class(class);
                if let (Some(name), Some(value)) = (parts.next(), parts.next()) {
                    selector = selector.with_attr(name, value);
                }
                let node = {
                    let dom = self.ctx.runner.dom();
                    let dom = dom.borrow();
                    taproot::matching_classes(&dom, &selector).first().copied()
                };
                match node {
                    Some(node) => {
                        self.ctx
                            .scroll_into_view(node, cambium_genet_winit_host::ScrollAlign::Start);
                        Ok(())
                    },
                    None => Err(format!("no .{class} for {rest:?}")),
                }
            },
            // astro-reveal-transit search|snapshot: the sealed transit reading of that form
            "astro-reveal-transit" => {
                let search = rest == "search";
                let id = self
                    .ctx
                    .runner
                    .state()
                    .consultation
                    .catalog
                    .timing
                    .transits
                    .iter()
                    .find(|r| {
                        matches!(r.form, crate::timing::transits::TransitForm::Search { .. })
                            == search
                    })
                    .map(|r| r.id.clone());
                match id {
                    Some(id) => self
                        .astrology_step(&format!(
                            "astro-reveal transit-reading data-key transits-{id}"
                        ))
                        .unwrap_or(Ok(())),
                    None => Err(format!("no {rest} transit reading")),
                }
            },
            _ => return None,
        };
        Some(result)
    }
}

/// Counts of the second-edition records, for `assert snap`.
pub(super) fn astrology_fields(
    snapshot: taproot::ProbeSnapshot,
    ui: &ConsultationUi,
) -> taproot::ProbeSnapshot {
    let timing = &ui.catalog.timing;
    snapshot
        .with_field("transit-count", timing.transits.len().to_string())
        .with_field("progression-count", timing.progressions.len().to_string())
        .with_field("return-count", timing.returns.len().to_string())
        .with_field("synastry-count", timing.synastry.len().to_string())
        .with_field("composite-count", timing.composites.len().to_string())
}
