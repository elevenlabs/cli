pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResellerLlmTokenUsage {
    pub charge_type: LlmChargeType,
    /// The LLM, as on your usage invoice; null for resellers not billed per model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Llm>,
    /// Tokens.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub quantity: f64,
}

impl ResellerLlmTokenUsage {
    pub fn builder() -> ResellerLlmTokenUsageBuilder {
        <ResellerLlmTokenUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResellerLlmTokenUsageBuilder {
    charge_type: Option<LlmChargeType>,
    model: Option<Llm>,
    quantity: Option<f64>,
}

impl ResellerLlmTokenUsageBuilder {
    pub fn charge_type(mut self, value: LlmChargeType) -> Self {
        self.charge_type = Some(value);
        self
    }

    pub fn model(mut self, value: Llm) -> Self {
        self.model = Some(value);
        self
    }

    pub fn quantity(mut self, value: f64) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResellerLlmTokenUsage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`charge_type`](ResellerLlmTokenUsageBuilder::charge_type)
    /// - [`quantity`](ResellerLlmTokenUsageBuilder::quantity)
    pub fn build(self) -> Result<ResellerLlmTokenUsage, BuildError> {
        Ok(ResellerLlmTokenUsage {
            charge_type: self.charge_type.ok_or_else(|| BuildError::missing_field("charge_type"))?,
            model: self.model,
            quantity: self.quantity.ok_or_else(|| BuildError::missing_field("quantity"))?,
        })
    }
}
