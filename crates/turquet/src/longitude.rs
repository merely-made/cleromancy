// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Sources of apparent ecliptic longitude that a search can follow.
//!
//! [`GeocentricPositionProvider`] answers only for an [`ApparentBody`]. A
//! [`LongitudeSource`] is any point with a longitude on the true ecliptic and
//! equinox of date at a TT epoch: a body, a fixed degree, or a later point
//! such as a lunar node. Longitude searches take sources, so a node, a minor
//! body or a natal degree can enter the same search as a planet.

use std::convert::Infallible;

use apparent::ApparentBody;
use foundation::{JulianDate, Longitude, Model, TerrestrialTime};
use provider::GeocentricPositionProvider;

/// A point's apparent longitude on the true ecliptic and equinox of date.
///
/// Within one calculation, repeated requests for the same epoch must return
/// the same longitude or error while `model()` and `data_snapshot()` are
/// unchanged.
pub trait LongitudeSource {
    type Error;

    /// Stable identity of the model behind the longitude.
    fn model(&self) -> Model;

    /// Runtime data snapshot, such as a kernel digest, when one exists.
    fn data_snapshot(&self) -> Option<&str> {
        None
    }

    /// Apparent longitude on the true ecliptic and equinox of date.
    ///
    /// # Errors
    ///
    /// Whatever the source's model refuses, such as an epoch outside a series.
    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error>;
}

/// One body's apparent longitude from a position provider.
#[derive(Clone, Copy, Debug)]
pub struct BodyLongitude<'a, P: 'a> {
    provider: &'a P,
    body: ApparentBody,
}

impl<'a, P: 'a> BodyLongitude<'a, P> {
    pub fn new(provider: &'a P, body: ApparentBody) -> Self {
        Self { provider, body }
    }

    pub fn body(&self) -> ApparentBody {
        self.body
    }
}

impl<'a, P: GeocentricPositionProvider + 'a> LongitudeSource for BodyLongitude<'a, P> {
    type Error = P::Error;

    fn model(&self) -> Model {
        self.provider.model()
    }

    fn data_snapshot(&self) -> Option<&str> {
        self.provider.data_snapshot()
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        self.provider
            .position(self.body, epoch)
            .map(|state| state.direction().longitude())
    }
}

/// A degree of the true ecliptic and equinox of date that does not move.
pub const FIXED_TROPICAL_LONGITUDE: Model = Model::new("fixed tropical longitude", "1");

/// A fixed tropical degree, such as a natal position used as a target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedLongitude(Longitude);

impl FixedLongitude {
    pub fn new(longitude: Longitude) -> Self {
        FixedLongitude(longitude)
    }
}

impl LongitudeSource for FixedLongitude {
    type Error = Infallible;

    fn model(&self) -> Model {
        FIXED_TROPICAL_LONGITUDE
    }

    fn longitude(&self, _epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        Ok(self.0)
    }
}
