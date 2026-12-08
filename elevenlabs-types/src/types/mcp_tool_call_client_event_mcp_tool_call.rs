pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum McpToolCallClientEventMcpToolCall {
        #[serde(rename = "loading")]
        #[non_exhaustive]
        Loading {
            #[serde(default)]
            service_id: String,
            #[serde(default)]
            tool_call_id: String,
            #[serde(default)]
            tool_name: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            tool_description: Option<String>,
            #[serde(default)]
            parameters: HashMap<String, serde_json::Value>,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<String>,
        },

        #[serde(rename = "awaiting_approval")]
        #[non_exhaustive]
        AwaitingApproval {
            #[serde(default)]
            service_id: String,
            #[serde(default)]
            tool_call_id: String,
            #[serde(default)]
            tool_name: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            tool_description: Option<String>,
            #[serde(default)]
            parameters: HashMap<String, serde_json::Value>,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            approval_timeout_secs: Option<i64>,
        },

        #[serde(rename = "success")]
        #[non_exhaustive]
        Success {
            #[serde(default)]
            service_id: String,
            #[serde(default)]
            tool_call_id: String,
            #[serde(default)]
            tool_name: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            tool_description: Option<String>,
            #[serde(default)]
            parameters: HashMap<String, serde_json::Value>,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<String>,
            #[serde(default)]
            result: Vec<HashMap<String, serde_json::Value>>,
        },

        #[serde(rename = "failure")]
        #[non_exhaustive]
        Failure {
            #[serde(default)]
            service_id: String,
            #[serde(default)]
            tool_call_id: String,
            #[serde(default)]
            tool_name: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            tool_description: Option<String>,
            #[serde(default)]
            parameters: HashMap<String, serde_json::Value>,
            #[serde(skip_serializing_if = "Option::is_none")]
            timestamp: Option<String>,
            #[serde(default)]
            error_message: String,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl McpToolCallClientEventMcpToolCall {
    pub fn loading(service_id: String, tool_call_id: String, tool_name: String, parameters: HashMap<String, serde_json::Value>) -> Self {
        Self::Loading { service_id, tool_call_id, tool_name, tool_description: None, parameters, timestamp: None }
    }

    pub fn awaiting_approval(service_id: String, tool_call_id: String, tool_name: String, parameters: HashMap<String, serde_json::Value>) -> Self {
        Self::AwaitingApproval { service_id, tool_call_id, tool_name, tool_description: None, parameters, timestamp: None, approval_timeout_secs: None }
    }

    pub fn success(service_id: String, tool_call_id: String, tool_name: String, parameters: HashMap<String, serde_json::Value>, result: Vec<HashMap<String, serde_json::Value>>) -> Self {
        Self::Success { service_id, tool_call_id, tool_name, tool_description: None, parameters, timestamp: None, result }
    }

    pub fn failure(service_id: String, tool_call_id: String, tool_name: String, parameters: HashMap<String, serde_json::Value>, error_message: String) -> Self {
        Self::Failure { service_id, tool_call_id, tool_name, tool_description: None, parameters, timestamp: None, error_message }
    }

    pub fn loading_with_tool_description(service_id: String, tool_call_id: String, tool_name: String, tool_description: String, parameters: HashMap<String, serde_json::Value>, timestamp: Option<String>) -> Self {
        Self::Loading { service_id, tool_call_id, tool_name, tool_description: Some(tool_description), parameters, timestamp }
    }

    pub fn loading_with_timestamp(service_id: String, tool_call_id: String, tool_name: String, tool_description: Option<String>, parameters: HashMap<String, serde_json::Value>, timestamp: String) -> Self {
        Self::Loading { service_id, tool_call_id, tool_name, tool_description, parameters, timestamp: Some(timestamp) }
    }

    pub fn awaiting_approval_with_tool_description(service_id: String, tool_call_id: String, tool_name: String, tool_description: String, parameters: HashMap<String, serde_json::Value>, timestamp: Option<String>, approval_timeout_secs: Option<i64>) -> Self {
        Self::AwaitingApproval { service_id, tool_call_id, tool_name, tool_description: Some(tool_description), parameters, timestamp, approval_timeout_secs }
    }

    pub fn awaiting_approval_with_timestamp(service_id: String, tool_call_id: String, tool_name: String, tool_description: Option<String>, parameters: HashMap<String, serde_json::Value>, timestamp: String, approval_timeout_secs: Option<i64>) -> Self {
        Self::AwaitingApproval { service_id, tool_call_id, tool_name, tool_description, parameters, timestamp: Some(timestamp), approval_timeout_secs }
    }

    pub fn awaiting_approval_with_approval_timeout_secs(service_id: String, tool_call_id: String, tool_name: String, tool_description: Option<String>, parameters: HashMap<String, serde_json::Value>, timestamp: Option<String>, approval_timeout_secs: i64) -> Self {
        Self::AwaitingApproval { service_id, tool_call_id, tool_name, tool_description, parameters, timestamp, approval_timeout_secs: Some(approval_timeout_secs) }
    }

    pub fn success_with_tool_description(service_id: String, tool_call_id: String, tool_name: String, tool_description: String, parameters: HashMap<String, serde_json::Value>, timestamp: Option<String>, result: Vec<HashMap<String, serde_json::Value>>) -> Self {
        Self::Success { service_id, tool_call_id, tool_name, tool_description: Some(tool_description), parameters, timestamp, result }
    }

    pub fn success_with_timestamp(service_id: String, tool_call_id: String, tool_name: String, tool_description: Option<String>, parameters: HashMap<String, serde_json::Value>, timestamp: String, result: Vec<HashMap<String, serde_json::Value>>) -> Self {
        Self::Success { service_id, tool_call_id, tool_name, tool_description, parameters, timestamp: Some(timestamp), result }
    }

    pub fn failure_with_tool_description(service_id: String, tool_call_id: String, tool_name: String, tool_description: String, parameters: HashMap<String, serde_json::Value>, timestamp: Option<String>, error_message: String) -> Self {
        Self::Failure { service_id, tool_call_id, tool_name, tool_description: Some(tool_description), parameters, timestamp, error_message }
    }

    pub fn failure_with_timestamp(service_id: String, tool_call_id: String, tool_name: String, tool_description: Option<String>, parameters: HashMap<String, serde_json::Value>, timestamp: String, error_message: String) -> Self {
        Self::Failure { service_id, tool_call_id, tool_name, tool_description, parameters, timestamp: Some(timestamp), error_message }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
