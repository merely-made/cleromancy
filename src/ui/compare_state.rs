use crate::chart_settings::ChartSettings;
use crate::timing::composite::{CompositeAngles, CompositeMethod, CompositeSettings};
use crate::timing::synastry::SynastrySettings;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct CompareState {
    pub(super) pair: Option<(String, String)>,
    pub(super) angles: bool,
    pub(super) overlays: bool,
    pub(super) composite_angles: CompositeAngles,
}

impl CompareState {
    pub(super) fn new() -> Self {
        Self {
            pair: None,
            angles: true,
            overlays: true,
            composite_angles: CompositeAngles::Midpoints,
        }
    }

    pub(super) fn other(&self, from: &str) -> Option<&str> {
        self.pair
            .as_ref()
            .filter(|(first, _)| first == from)
            .map(|(_, second)| second.as_str())
    }

    pub(super) fn synastry(&self, chart: &ChartSettings) -> SynastrySettings {
        SynastrySettings {
            angles: self.angles,
            overlays: self.overlays,
            ..SynastrySettings::new(chart)
        }
    }

    pub(super) fn composite(
        &self,
        method: CompositeMethod,
        chart: &ChartSettings,
    ) -> CompositeSettings {
        CompositeSettings {
            angles: self.composite_angles,
            ..CompositeSettings::new(method, chart)
        }
    }
}
