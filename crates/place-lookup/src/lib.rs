use std::collections::HashMap;
use std::sync::OnceLock;

mod fold;
pub mod format;

pub use fold::fold;
use format::{DecodeError, IndexData, NO_REGION, WORD_INSIDE};

const EMBEDDED: &[u8] = include_bytes!("../data/places.bin");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place<'a> {
    pub source_id: u32,
    pub name: &'a str,
    pub ascii_name: &'a str,
    pub region: Option<&'a str>,
    pub country_code: &'a str,
    pub country: &'a str,
    pub latitude_microdegrees: i32,
    pub longitude_microdegrees: i32,
    pub population: u32,
    pub zone: &'a str,
}

#[derive(Debug)]
pub struct PlaceIndex {
    data: IndexData,
    keys: String,
    key_starts: Vec<u32>,
}

impl PlaceIndex {
    pub fn embedded() -> &'static PlaceIndex {
        static INDEX: OnceLock<PlaceIndex> = OnceLock::new();
        INDEX.get_or_init(|| Self::from_bytes(EMBEDDED).expect("the embedded index decodes"))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut data = format::decode(bytes)?;
        let count = data.key_places.len();
        let tails = data.key_tails.as_bytes();
        let mut keys: Vec<u8> = Vec::with_capacity(tails.len() * 2);
        let mut key_starts = Vec::with_capacity(count + 1);
        key_starts.push(0u32);
        let (mut previous, mut tail_at) = (0usize, 0usize);
        for i in 0..count {
            let shared = usize::from(data.key_shared[i]);
            let tail = usize::from(data.key_tail_lengths[i]);
            let start = keys.len();
            if shared > start - previous {
                return Err(DecodeError::Inconsistent(
                    "a key shares more than its predecessor",
                ));
            }
            keys.extend_from_within(previous..previous + shared);
            keys.extend_from_slice(&tails[tail_at..tail_at + tail]);
            tail_at += tail;
            previous = start;
            key_starts.push(
                u32::try_from(keys.len())
                    .map_err(|_| DecodeError::Inconsistent("keys exceed four gigabytes"))?,
            );
        }
        let keys =
            String::from_utf8(keys).map_err(|_| DecodeError::Inconsistent("a key is not UTF-8"))?;
        if !key_starts
            .iter()
            .all(|&at| keys.is_char_boundary(at as usize))
        {
            return Err(DecodeError::Inconsistent("a key starts inside a character"));
        }
        data.key_tails = String::new();
        data.key_shared = Vec::new();
        data.key_tail_lengths = Vec::new();
        Ok(Self {
            data,
            keys,
            key_starts,
        })
    }

    pub fn data_version(&self) -> &str {
        &self.data.source
    }

    pub fn len(&self) -> usize {
        self.data.places.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.places.is_empty()
    }

    pub fn zones(&self) -> impl Iterator<Item = &str> {
        self.data.zones.iter().map(String::as_str)
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<Place<'_>> {
        let (name, qualifier) = match query.split_once(',') {
            Some((name, rest)) => (name, Some(fold(rest)).filter(|q| !q.is_empty())),
            None => (query, None),
        };
        let wanted = fold(name);
        if wanted.is_empty() || limit == 0 {
            return Vec::new();
        }
        let count = self.data.key_places.len();
        let lo = partition(count, |i| self.key(i) < wanted.as_str());
        let hi = partition(count, |i| {
            let key = self.key(i);
            key < wanted.as_str() || key.starts_with(&wanted)
        });
        let mut best: HashMap<u32, u8> = HashMap::new();
        for i in lo..hi {
            let stored = self.data.key_places[i];
            let word = u8::from(stored & WORD_INSIDE != 0);
            let rank = 2 * u8::from(self.key(i) != wanted) + word;
            let entry = best.entry(stored & !WORD_INSIDE).or_insert(rank);
            *entry = (*entry).min(rank);
        }
        let mut found: Vec<(u8, u32)> = best
            .into_iter()
            .map(|(place, rank)| (rank, place))
            .filter(|&(_, place)| {
                qualifier
                    .as_deref()
                    .is_none_or(|q| self.qualifies(place, q))
            })
            .collect();
        found.sort_by_key(|&(rank, place)| {
            let population = self.data.places[place as usize].population;
            (rank, std::cmp::Reverse(population), place)
        });
        found
            .into_iter()
            .take(limit)
            .map(|(_, place)| self.place(place))
            .collect()
    }

    pub fn by_source_id(&self, source_id: u32) -> Option<Place<'_>> {
        let index = self
            .data
            .places
            .iter()
            .position(|place| place.source_id == source_id)?;
        Some(self.place(index as u32))
    }

    fn key(&self, i: usize) -> &str {
        &self.keys[self.key_starts[i] as usize..self.key_starts[i + 1] as usize]
    }

    fn qualifies(&self, place: u32, qualifier: &str) -> bool {
        let found = self.place(place);
        found.country_code.eq_ignore_ascii_case(qualifier)
            || fold(found.country).starts_with(qualifier)
            || found
                .region
                .is_some_and(|region| fold(region).starts_with(qualifier))
    }

    fn place(&self, index: u32) -> Place<'_> {
        let stored = &self.data.places[index as usize];
        let country = &self.data.countries[usize::from(stored.country)];
        Place {
            source_id: stored.source_id,
            name: &stored.name,
            ascii_name: if stored.ascii_name.is_empty() {
                &stored.name
            } else {
                &stored.ascii_name
            },
            region: (stored.region != NO_REGION)
                .then(|| self.data.regions[stored.region as usize].as_str()),
            country_code: &country.code,
            country: &country.name,
            latitude_microdegrees: stored.latitude_microdegrees,
            longitude_microdegrees: stored.longitude_microdegrees,
            population: stored.population,
            zone: &self.data.zones[usize::from(stored.zone)],
        }
    }
}

fn partition(count: usize, before: impl Fn(usize) -> bool) -> usize {
    let (mut lo, mut hi) = (0, count);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if before(mid) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}
