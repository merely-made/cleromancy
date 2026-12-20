#![cfg_attr(doctest, doc = include_str!("../tests/doctests.md"))]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

extern crate hifitime;
extern crate sofars;

#[cfg(feature = "verify")]
extern crate anise;
#[cfg(feature = "verify")]
extern crate sha2;

#[macro_use]
mod util;

#[macro_use]
mod coords;
mod aberr;
mod angle;
pub mod apparent;
pub mod ayanamsa;
mod asteroid;
mod atmos;
mod binary_star;
mod consts;
mod ecliptic;
pub mod equatorial;
pub mod events;
pub mod eop;
pub mod foundation;
pub mod houses;
mod interpol;
pub mod longitude;
mod lunar;
pub mod lunar_points;
pub mod minor_body;
mod misc;
pub mod motion;
mod nutation;
pub mod observer;
mod orbit;
pub mod orientation;
mod parallax;
mod planet;
mod pluto;
mod precess;
pub mod provider;
mod star;
pub mod stars;
mod sun;
mod time;
pub mod timescale;
mod transit;

pub mod compat;
#[cfg(feature = "verify")]
pub mod verify;
