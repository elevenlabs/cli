pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerChannelPoolCounter {
    #[serde(default)]
    pub channels: Vec<UsageChannel>,
    /// Minutes, or messages for chat.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub units_used: f64,
}

impl ResellerChannelPoolCounter {
    pub fn builder() -> ResellerChannelPoolCounterBuilder {
        <ResellerChannelPoolCounterBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerChannelPoolCounterBuilder {
    channels: Option<Vec<UsageChannel>>,
    units_used: Option<f64>,
}

impl ResellerChannelPoolCounterBuilder {
    pub fn channels(mut self, value: Vec<UsageChannel>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn units_used(mut self, value: f64) -> Self {
        self.units_used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerChannelPoolCounter`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channels`](ResellerChannelPoolCounterBuilder::channels)
    /// - [`units_used`](ResellerChannelPoolCounterBuilder::units_used)
    pub fn build(self) -> Result<ResellerChannelPoolCounter, BuildError> {
        Ok(ResellerChannelPoolCounter {
            channels: self.channels.ok_or_else(|| BuildError::missing_field("channels"))?,
            units_used: self.units_used.ok_or_else(|| BuildError::missing_field("units_used"))?,
        })
    }
}
