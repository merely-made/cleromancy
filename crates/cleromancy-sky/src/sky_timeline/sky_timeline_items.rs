use super::*;

impl SkyTimeline {
    pub fn items(&self) -> &[SkyTimelineItem] {
        &self.items
    }

    pub fn receipt(&self) -> &SkyDerivationReceipt {
        &self.receipt
    }

    pub fn local_time(&self, item: &SkyTimelineItem) -> Result<ZonedDateTime, SkyLocalTimeError> {
        self.receipt.day.local_time(item.instant())
    }
}
