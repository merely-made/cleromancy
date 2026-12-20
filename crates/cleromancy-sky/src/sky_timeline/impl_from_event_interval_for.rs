use super::*;

impl From<EventInterval> for SkyFactSpan {
    fn from(interval: EventInterval) -> Self {
        Self {
            start: interval.start(),
            end: interval.end(),
        }
    }
}
