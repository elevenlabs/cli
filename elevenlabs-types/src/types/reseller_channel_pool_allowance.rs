pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ResellerChannelPoolAllowance {
    #[serde(default)]
    pub channels: Vec<UsageChannel>,
    /// Minutes, or messages for chat.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub included_units: f64,
}

impl ResellerChannelPoolAllowance {
    pub fn builder() -> ResellerChannelPoolAllowanceBuilder {
        <ResellerChannelPoolAllowanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerChannelPoolAllowanceBuilder {
    channels: Option<Vec<UsageChannel>>,
    included_units: Option<f64>,
}

impl ResellerChannelPoolAllowanceBuilder {
    pub fn channels(mut self, value: Vec<UsageChannel>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn included_units(mut self, value: f64) -> Self {
        self.included_units = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerChannelPoolAllowance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channels`](ResellerChannelPoolAllowanceBuilder::channels)
    /// - [`included_units`](ResellerChannelPoolAllowanceBuilder::included_units)
    pub fn build(self) -> Result<ResellerChannelPoolAllowance, BuildError> {
        Ok(ResellerChannelPoolAllowance {
            channels: self.channels.ok_or_else(|| BuildError::missing_field("channels"))?,
            included_units: self.included_units.ok_or_else(|| BuildError::missing_field("included_units"))?,
        })
    }
}
