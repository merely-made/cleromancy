// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Clockwise from Aries. The linked chart, never the chart picker or live sky.

use super::{ConsultationUi, ConsultationView};
use crate::{
    StoredAstrologyChart, ZodiacSign,
    ui::table::{SkyBand, SkyLabels, TableSettings},
};
use cambium::el;

pub(super) fn surround(
    cloth: ConsultationView,
    chart: Option<&StoredAstrologyChart>,
    settings: TableSettings,
    height: f32,
) -> ConsultationView {
    let Some(chart) = chart.filter(|_| settings.sky_band != SkyBand::Off) else {
        return cloth;
    };
    let mut sides = Vec::new();
    for side in 0..4 {
        let vertical = side % 2 == 1;
        let mut cells = Vec::new();
        for i in 0..3 {
            let index = 3 * side + i;
            let sign = ZodiacSign::from_longitude(index * 30_000);
            let name = format!("{sign:?}");
            let label = match settings.sky_labels {
                SkyLabels::Glyphs => char::from_u32(0x2648 + index).unwrap().to_string(),
                SkyLabels::Names => name.clone(),
            };
            let mut items: Vec<ConsultationView> =
                vec![Box::new(el::<_, ConsultationUi, ()>("strong", label))];
            let mut bodies = Vec::new();
            let mut marks = Vec::new();
            for p in &chart.chart.positions {
                if p.longitude_millidegrees / 30_000 != index {
                    continue;
                }
                bodies.push(match settings.sky_labels {
                    SkyLabels::Names => p.body.clone(),
                    SkyLabels::Glyphs => glyph(&p.body).to_string(),
                });
                if settings.sky_band == SkyBand::SignsAndPlanets {
                    let offset = (p.longitude_millidegrees % 30_000) as f32 / 300.;
                    marks.push(Box::new(
                        el::<_, ConsultationUi, ()>("span", ())
                            .attr("class", "sky-tick")
                            .attr(
                                "style",
                                format!("left:{}%", if side == 2 { 100. - offset } else { offset }),
                            )
                            .attr("data-longitude", p.longitude_millidegrees.to_string())
                            .attr(
                                "title",
                                format!(
                                    "{} · {}°",
                                    p.body,
                                    p.longitude_millidegrees as f32 / 1000.
                                ),
                            ),
                    ) as ConsultationView);
                }
            }
            let occupied = !bodies.is_empty() && settings.sky_band == SkyBand::SignsAndPlanets;
            if occupied {
                items.push(Box::new(el::<_, ConsultationUi, ()>(
                    "span",
                    format!(" {}", bodies.join(" ")),
                )));
            }
            items.extend(marks);
            cells.push(Box::new(
                el::<_, ConsultationUi, ()>("div", items)
                    .attr(
                        "class",
                        if occupied {
                            "sky-sign occupied"
                        } else {
                            "sky-sign"
                        },
                    )
                    .attr("data-key", format!("sky-sign:{name}")),
            ) as ConsultationView);
        }
        let mut strip = el::<_, ConsultationUi, ()>("div", cells).attr(
            "class",
            [
                "sky-edge north",
                "sky-edge east",
                "sky-edge south",
                "sky-edge west",
            ][side as usize],
        );
        if vertical {
            strip = strip.attr("style", format!("width:{height}px"));
        }
        sides.push(Box::new(strip) as ConsultationView);
    }
    let bottom = sides.remove(2);
    let top = sides.remove(0);
    sides.push(cloth);
    let middle = Box::new(el::<_, ConsultationUi, ()>("div", sides).attr("class", "sky-middle"))
        as ConsultationView;
    Box::new(
        el::<_, ConsultationUi, ()>(
            "div",
            vec![
                Box::new(
                    el::<_, ConsultationUi, ()>(
                        "div",
                        format!("Linked chart · {}", chart.chart.moment.instant_utc),
                    )
                    .attr("class", "sky-time")
                    .attr("data-key", "sky-time"),
                ) as ConsultationView,
                top,
                middle,
                bottom,
            ],
        )
        .attr("class", "sky-band")
        .attr("data-key", "sky-band")
        .attr("role", "group")
        .attr(
            "aria-label",
            "Sky of the chart saved alongside this reading",
        ),
    )
}

pub(super) fn glyph(body: &str) -> &str {
    match body.to_ascii_lowercase().as_str() {
        "sun" => "☉",
        "moon" => "☽",
        "mercury" => "☿",
        "venus" => "♀",
        "mars" => "♂",
        "jupiter" => "♃",
        "saturn" => "♄",
        "uranus" => "♅",
        "neptune" => "♆",
        "pluto" => "♇",
        "earth" => "♁",
        _ => body,
    }
}
