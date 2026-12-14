pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An allowance; each of its channels draws one unit per minute or message.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ChannelPool {
    #[serde(default)]
    pub channels: Vec<UsageChannel>,
    /// Minutes for voice pools, messages for chat.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub included_units: f64,
    /// Shown per minute or message past the allowance; never billed by us. Null for a hard cap.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub overage_price_per_unit_usd: Option<f64>,
}

impl ChannelPool {
    pub fn builder() -> ChannelPoolBuilder {
        <ChannelPoolBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChannelPoolBuilder {
    channels: Option<Vec<UsageChannel>>,
    included_units: Option<f64>,
    overage_price_per_unit_usd: Option<f64>,
}

impl ChannelPoolBuilder {
    pub fn channels(mut self, value: Vec<UsageChannel>) -> Self {
        self.channels = Some(value);
        self
    }

    pub fn included_units(mut self, value: f64) -> Self {
        self.included_units = Some(value);
        self
    }

    pub fn overage_price_per_unit_usd(mut self, value: f64) -> Self {
        self.overage_price_per_unit_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ChannelPool`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channels`](ChannelPoolBuilder::channels)
    /// - [`included_units`](ChannelPoolBuilder::included_units)
    pub fn build(self) -> Result<ChannelPool, BuildError> {
        Ok(ChannelPool {
            channels: self.channels.ok_or_else(|| BuildError::missing_field("channels"))?,
            included_units: self.included_units.ok_or_else(|| BuildError::missing_field("included_units"))?,
            overage_price_per_unit_usd: self.overage_price_per_unit_usd,
        })
    }
}
