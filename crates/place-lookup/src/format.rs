use serde::{Deserialize, Serialize};
use std::fmt;

pub const MAGIC: &[u8; 8] = b"PLACEIDX";
pub const FORMAT_VERSION: u16 = 1;
pub const NO_REGION: u32 = u32::MAX;
pub const WORD_INSIDE: u32 = 1 << 31;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexData {
    pub source: String,
    pub countries: Vec<Country>,
    pub regions: Vec<String>,
    pub zones: Vec<String>,
    pub places: Vec<StoredPlace>,
    pub key_tails: String,
    pub key_shared: Vec<u8>,
    pub key_tail_lengths: Vec<u16>,
    pub key_places: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPlace {
    pub source_id: u32,
    pub name: String,
    pub ascii_name: String,
    pub region: u32,
    pub country: u16,
    pub latitude_microdegrees: i32,
    pub longitude_microdegrees: i32,
    pub population: u32,
    pub zone: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    NotAnIndex,
    Version(u16),
    Inflate,
    Postcard,
    Inconsistent(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnIndex => write!(f, "not a place index"),
            Self::Version(version) => write!(f, "place index format {version} is not readable"),
            Self::Inflate => write!(f, "place index does not inflate"),
            Self::Postcard => write!(f, "place index does not decode"),
            Self::Inconsistent(what) => write!(f, "place index is inconsistent: {what}"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode(data: &IndexData) -> Vec<u8> {
    let payload = postcard::to_allocvec(data).expect("index data serializes");
    let mut out = Vec::with_capacity(payload.len() / 2);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec(&payload, 9));
    out
}

pub fn decode(bytes: &[u8]) -> Result<IndexData, DecodeError> {
    let rest = bytes.strip_prefix(MAGIC).ok_or(DecodeError::NotAnIndex)?;
    let (version, body) = rest.split_at_checked(2).ok_or(DecodeError::NotAnIndex)?;
    let version = u16::from_le_bytes([version[0], version[1]]);
    if version != FORMAT_VERSION {
        return Err(DecodeError::Version(version));
    }
    let payload =
        miniz_oxide::inflate::decompress_to_vec(body).map_err(|_| DecodeError::Inflate)?;
    let data: IndexData = postcard::from_bytes(&payload).map_err(|_| DecodeError::Postcard)?;
    check(&data)?;
    Ok(data)
}

fn check(data: &IndexData) -> Result<(), DecodeError> {
    if data.key_tail_lengths.len() != data.key_places.len()
        || data.key_shared.len() != data.key_places.len()
    {
        return Err(DecodeError::Inconsistent("key tables differ in length"));
    }
    let mut end = 0usize;
    for &length in &data.key_tail_lengths {
        end += usize::from(length);
        if !data.key_tails.is_char_boundary(end) {
            return Err(DecodeError::Inconsistent("a key ends inside a character"));
        }
    }
    if end != data.key_tails.len() {
        return Err(DecodeError::Inconsistent(
            "key lengths do not cover the key text",
        ));
    }
    let places = data.places.len();
    if data
        .key_places
        .iter()
        .any(|&p| (p & !WORD_INSIDE) as usize >= places)
    {
        return Err(DecodeError::Inconsistent("a key names no place"));
    }
    for place in &data.places {
        if usize::from(place.country) >= data.countries.len()
            || usize::from(place.zone) >= data.zones.len()
            || (place.region != NO_REGION && place.region as usize >= data.regions.len())
        {
            return Err(DecodeError::Inconsistent(
                "a place names a missing table row",
            ));
        }
    }
    Ok(())
}
