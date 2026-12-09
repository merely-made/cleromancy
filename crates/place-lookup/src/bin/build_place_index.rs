// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Maintainer tool: GeoNames dump files in, `data/places.bin` out.
//!
//! ```text
//! cargo run --release --bin build_place_index -- \
//!     <cities5000.txt> <admin1CodesASCII.txt> <countryInfo.txt> <dump date> <out>
//! ```

use std::collections::{BTreeMap, HashMap};
use std::fs;

use place_lookup::fold;
use place_lookup::format::{Country, IndexData, NO_REGION, StoredPlace, WORD_INSIDE, encode};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cities, admin1, countries, dump_date, out] = args.as_slice() else {
        eprintln!("usage: build_place_index <cities> <admin1> <countries> <dump date> <out>");
        std::process::exit(2);
    };
    let data = build(&read(cities), &read(admin1), &read(countries), dump_date);
    let bytes = encode(&data);
    fs::write(out, &bytes).expect("the output path is writable");
    println!(
        "{} places, {} keys, {} tail bytes, {} bytes written",
        data.places.len(),
        data.key_places.len(),
        data.key_tails.len(),
        bytes.len()
    );
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

fn build(cities: &str, admin1: &str, countries: &str, dump_date: &str) -> IndexData {
    let mut country_rows: Vec<Country> = countries
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            Country {
                code: fields[0].to_string(),
                name: fields[4].to_string(),
            }
        })
        .collect();
    let region_names: HashMap<&str, &str> = admin1
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some((fields.next()?, fields.next()?))
        })
        .collect();
    let mut regions: Vec<String> = Vec::new();
    let mut region_index: HashMap<String, u32> = HashMap::new();
    let mut zones: Vec<String> = Vec::new();
    let mut zone_index: HashMap<String, u16> = HashMap::new();
    let mut places = Vec::new();
    let mut keys: Vec<(String, u32)> = Vec::new();
    for line in cities.lines().filter(|line| !line.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 19, "a cities row has 19 fields: {line}");
        let country = match country_rows.iter().position(|c| c.code == f[8]) {
            Some(index) => index,
            None => {
                country_rows.push(Country {
                    code: f[8].to_string(),
                    name: f[8].to_string(),
                });
                country_rows.len() - 1
            },
        };
        let region = region_names
            .get(format!("{}.{}", f[8], f[10]).as_str())
            .map_or(NO_REGION, |name| {
                *region_index.entry(name.to_string()).or_insert_with(|| {
                    regions.push(name.to_string());
                    (regions.len() - 1) as u32
                })
            });
        let zone = *zone_index.entry(f[17].to_string()).or_insert_with(|| {
            zones.push(f[17].to_string());
            u16::try_from(zones.len() - 1).expect("fewer than 65,536 zones")
        });
        let index = places.len() as u32;
        places.push(StoredPlace {
            source_id: f[0].parse().expect("numeric GeoNames id"),
            name: f[1].to_string(),
            ascii_name: if f[2] == f[1] {
                String::new()
            } else {
                f[2].to_string()
            },
            region,
            country: u16::try_from(country).expect("fewer than 65,536 countries"),
            latitude_microdegrees: microdegrees(f[4]),
            longitude_microdegrees: microdegrees(f[5]),
            population: f[14].parse().unwrap_or(0),
            zone,
        });
        // Every word of the name and ASCII name starts a key, marked as a
        // word inside; alternate names are keys whole, which keeps the index
        // near half the size. A key that is also a whole name stays whole.
        let mut own: BTreeMap<String, bool> = BTreeMap::new();
        for text in [f[1], f[2]] {
            let folded = fold(text);
            for (at, _) in folded.match_indices(' ') {
                own.entry(folded[at + 1..].to_string()).or_insert(true);
            }
            own.insert(folded, false);
        }
        for alternate in f[3].split(',') {
            own.insert(fold(alternate), false);
        }
        own.remove("");
        keys.extend(
            own.into_iter()
                .map(|(key, word)| (key, index | if word { WORD_INSIDE } else { 0 })),
        );
    }
    keys.sort();
    let mut key_tails = String::new();
    let mut key_shared = Vec::with_capacity(keys.len());
    let mut key_tail_lengths = Vec::with_capacity(keys.len());
    let mut key_places = Vec::with_capacity(keys.len());
    let mut previous = "";
    for (key, place) in &keys {
        let shared = shared_prefix(previous, key);
        key_shared.push(shared as u8);
        let tail = &key[shared..];
        key_tail_lengths.push(u16::try_from(tail.len()).expect("a key under 64 KiB"));
        key_tails.push_str(tail);
        key_places.push(*place);
        previous = key;
    }
    IndexData {
        source: format!(
            "GeoNames cities5000, admin1CodesASCII and countryInfo, dump of {dump_date}; CC BY 4.0, https://www.geonames.org/"
        ),
        countries: country_rows,
        regions,
        zones,
        places,
        key_tails,
        key_shared,
        key_tail_lengths,
        key_places,
    }
}

/// Bytes two keys share, at a character boundary and at most 255.
fn shared_prefix(a: &str, b: &str) -> usize {
    let mut shared = a
        .bytes()
        .zip(b.bytes())
        .take(255)
        .take_while(|(x, y)| x == y)
        .count();
    while !b.is_char_boundary(shared) {
        shared -= 1;
    }
    shared
}

fn microdegrees(text: &str) -> i32 {
    let degrees: f64 = text.parse().expect("decimal degrees");
    (degrees * 1e6).round() as i32
}
