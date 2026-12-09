// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A reading's fixed stars: where each stands and which chart points touch
//! it within the orb.

use cambium::el;

use super::super::settings::{degrees, point_name};
use super::signed_degrees;
use crate::chart::stars::StarReceipt;
use crate::ui::view::ConsultationView;

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

fn star_label(receipt: &StarReceipt, id: &str) -> String {
    let number = id.rsplit(':').next().unwrap_or(id);
    match receipt
        .positions
        .iter()
        .find(|star| star.id == id)
        .and_then(|star| star.name.as_deref())
    {
        Some(name) => format!("{name} (HR {number})"),
        None => format!("HR {number}"),
    }
}

pub(super) fn stars(receipt: &StarReceipt, details: bool) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h3", "Fixed stars"))];
    if receipt.contacts.is_empty() {
        views.push(p(format!(
            "No chart point is within {}° of a chosen star.",
            degrees(receipt.orb_microdegrees)
        )));
    }
    for contact in &receipt.contacts {
        views.push(p(format!(
            "{} with {}: {}° {}.",
            point_name(&contact.point),
            star_label(receipt, &contact.star),
            degrees(contact.deviation_microdegrees.unsigned_abs()),
            if contact.deviation_microdegrees >= 0 {
                "past the star"
            } else {
                "before the star"
            }
        )));
    }
    for star in &receipt.positions {
        let mut line = format!(
            "{} at {:?} {:.3}° · magnitude {:.2} · declination {}°",
            star_label(receipt, &star.id),
            crate::chart::sign_of(star.longitude_microdegrees),
            f64::from(star.longitude_microdegrees % 30_000_000) / 1e6,
            f64::from(star.magnitude_millis) / 1000.0,
            signed_degrees(star.declination_microdegrees),
        );
        if details {
            line.push_str(&format!(
                " · ecliptic latitude {}°",
                signed_degrees(star.latitude_microdegrees)
            ));
        }
        views.push(p(line));
    }
    if details {
        views.push(p(format!(
            "Stars from {}; {}; schema {}, {}.",
            receipt.catalogue, receipt.model, receipt.schema, receipt.method
        )));
    }
    views
}
