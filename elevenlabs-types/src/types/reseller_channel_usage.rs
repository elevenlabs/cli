pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResellerChannelUsage {
    pub channel: UsageChannel,
    /// Minutes, or messages for chat_message.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub quantity: f64,
}

impl ResellerChannelUsage {
    pub fn builder() -> ResellerChannelUsageBuilder {
        <ResellerChannelUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerChannelUsageBuilder {
    channel: Option<UsageChannel>,
    quantity: Option<f64>,
}

impl ResellerChannelUsageBuilder {
    pub fn channel(mut self, value: UsageChannel) -> Self {
        self.channel = Some(value);
        self
    }

    pub fn quantity(mut self, value: f64) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerChannelUsage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel`](ResellerChannelUsageBuilder::channel)
    /// - [`quantity`](ResellerChannelUsageBuilder::quantity)
    pub fn build(self) -> Result<ResellerChannelUsage, BuildError> {
        Ok(ResellerChannelUsage {
            channel: self.channel.ok_or_else(|| BuildError::missing_field("channel"))?,
            quantity: self.quantity.ok_or_else(|| BuildError::missing_field("quantity"))?,
        })
    }
}
