use crate::reading::ReadingError;

pub trait EntropySource {
    fn next_u64(&mut self) -> Result<u64, ReadingError>;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OsEntropy;

impl EntropySource for OsEntropy {
    fn next_u64(&mut self) -> Result<u64, ReadingError> {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).map_err(|error| ReadingError::Entropy(error.to_string()))?;
        Ok(u64::from_le_bytes(bytes))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    pub sample: u64,
    pub event_nonce: String,
}

pub fn draw_below(entropy: &mut impl EntropySource, upper: u64) -> Result<Draw, ReadingError> {
    if upper == 0 {
        return Err(ReadingError::EmptyWeight);
    }
    let limit = u64::MAX - (u64::MAX % upper);
    let sample = loop {
        let raw = entropy.next_u64()?;
        if raw < limit {
            break raw % upper;
        }
    };
    let high = entropy.next_u64()?;
    let low = entropy.next_u64()?;
    Ok(Draw {
        sample,
        event_nonce: format!("{high:016x}{low:016x}"),
    })
}
