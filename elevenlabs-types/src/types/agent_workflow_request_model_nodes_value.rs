pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum AgentWorkflowRequestModelNodesValue {
        #[serde(rename = "end")]
        #[non_exhaustive]
        End {
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            outcome: Option<WorkflowEndNodeOutcome>,
        },

        #[serde(rename = "override_agent")]
        #[non_exhaustive]
        OverrideAgent {
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            additional_prompt: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            additional_tool_ids: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            entry_behavior: Option<EntryBehavior>,
            #[serde(skip_serializing_if = "Option::is_none")]
            allow_interruptions_on_entry: Option<bool>,
        },

        #[serde(rename = "phone_number")]
        #[non_exhaustive]
        PhoneNumber {
            #[serde(skip_serializing_if = "Option::is_none")]
            custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>,
            transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination,
            #[serde(skip_serializing_if = "Option::is_none")]
            transfer_type: Option<TransferTypeEnum>,
            #[serde(skip_serializing_if = "Option::is_none")]
            sip_refer_play_dialtone: Option<bool>,
            #[serde(skip_serializing_if = "Option::is_none")]
            uui: Option<UuiTransferConfig>,
            #[serde(skip_serializing_if = "Option::is_none")]
            post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>,
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>,
        },

        #[serde(rename = "say")]
        #[non_exhaustive]
        Say {
            #[serde(default)]
            label: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            additional_prompt: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            additional_tool_ids: Option<Vec<String>>,
            message: WorkflowSayNodeModelInputMessage,
            #[serde(skip_serializing_if = "Option::is_none")]
            wait_for_speech_completion: Option<bool>,
            #[serde(skip_serializing_if = "Option::is_none")]
            wait_for_user_response: Option<bool>,
        },

        #[serde(rename = "standalone_agent")]
        #[non_exhaustive]
        StandaloneAgent {
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            agent_id: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            branch_id: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            node_id: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            delay_ms: Option<i64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            transfer_message: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            enable_transferred_agent_first_message: Option<bool>,
            #[serde(skip_serializing_if = "Option::is_none")]
            preserve_client_tts_overrides: Option<bool>,
            #[serde(skip_serializing_if = "Option::is_none")]
            preserve_voice_settings: Option<bool>,
        },

        #[serde(rename = "start")]
        #[non_exhaustive]
        Start {
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
        },

        #[serde(rename = "start_procedure")]
        #[non_exhaustive]
        StartProcedure {
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(default)]
            procedure_id: String,
        },

        #[serde(rename = "tool")]
        #[non_exhaustive]
        Tool {
            #[serde(skip_serializing_if = "Option::is_none")]
            label: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            tools: Option<Vec<WorkflowToolLocator>>,
        },

        #[serde(rename = "update_state")]
        #[non_exhaustive]
        UpdateState {
            #[serde(default)]
            label: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            position: Option<PositionInput>,
            #[serde(skip_serializing_if = "Option::is_none")]
            edge_order: Option<Vec<String>>,
            #[serde(default)]
            updates: Vec<WorkflowStateUpdateInput>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl AgentWorkflowRequestModelNodesValue {
    pub fn end() -> Self {
        Self::End { label: None, position: None, edge_order: None, outcome: None }
    }

    pub fn override_agent() -> Self {
        Self::OverrideAgent { label: None, position: None, edge_order: None, conversation_config: None, additional_prompt: None, additional_knowledge_base: None, additional_tool_ids: None, entry_behavior: None, allow_interruptions_on_entry: None }
    }

    pub fn phone_number(transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination) -> Self {
        Self::PhoneNumber { custom_sip_headers: None, transfer_destination, transfer_type: None, sip_refer_play_dialtone: None, uui: None, post_dial_digits: None, label: None, position: None, edge_order: None, provider_configs: None }
    }

    pub fn say(label: String, message: WorkflowSayNodeModelInputMessage) -> Self {
        Self::Say { label, position: None, edge_order: None, conversation_config: None, additional_prompt: None, additional_knowledge_base: None, additional_tool_ids: None, message, wait_for_speech_completion: None, wait_for_user_response: None }
    }

    pub fn standalone_agent() -> Self {
        Self::StandaloneAgent { label: None, position: None, edge_order: None, agent_id: None, branch_id: None, node_id: None, delay_ms: None, transfer_message: None, enable_transferred_agent_first_message: None, preserve_client_tts_overrides: None, preserve_voice_settings: None }
    }

    pub fn start() -> Self {
        Self::Start { label: None, position: None, edge_order: None }
    }

    pub fn start_procedure(procedure_id: String) -> Self {
        Self::StartProcedure { label: None, position: None, edge_order: None, procedure_id }
    }

    pub fn tool() -> Self {
        Self::Tool { label: None, position: None, edge_order: None, tools: None }
    }

    pub fn update_state(label: String, updates: Vec<WorkflowStateUpdateInput>) -> Self {
        Self::UpdateState { label, position: None, edge_order: None, updates }
    }

    pub fn end_with_label(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, outcome: Option<WorkflowEndNodeOutcome>) -> Self {
        Self::End { label: Some(label), position, edge_order, outcome }
    }

    pub fn end_with_position(label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>, outcome: Option<WorkflowEndNodeOutcome>) -> Self {
        Self::End { label, position: Some(position), edge_order, outcome }
    }

    pub fn end_with_edge_order(label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>, outcome: Option<WorkflowEndNodeOutcome>) -> Self {
        Self::End { label, position, edge_order: Some(edge_order), outcome }
    }

    pub fn end_with_outcome(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, outcome: WorkflowEndNodeOutcome) -> Self {
        Self::End { label, position, edge_order, outcome: Some(outcome) }
    }

    pub fn override_agent_with_label(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label: Some(label), position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_position(label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position: Some(position), edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_edge_order(label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position, edge_order: Some(edge_order), conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_conversation_config(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: ConversationalConfigApiModelWorkflowOverrideInput, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position, edge_order, conversation_config: Some(conversation_config), additional_prompt, additional_knowledge_base, additional_tool_ids, entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_additional_prompt(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: String, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position, edge_order, conversation_config, additional_prompt: Some(additional_prompt), additional_knowledge_base, additional_tool_ids, entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_additional_knowledge_base(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Vec<KnowledgeBaseLocator>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base: Some(additional_knowledge_base), additional_tool_ids, entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_additional_tool_ids(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Vec<String>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids: Some(additional_tool_ids), entry_behavior, allow_interruptions_on_entry }
    }

    pub fn override_agent_with_entry_behavior(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: EntryBehavior, allow_interruptions_on_entry: Option<bool>) -> Self {
        Self::OverrideAgent { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, entry_behavior: Some(entry_behavior), allow_interruptions_on_entry }
    }

    pub fn override_agent_with_allow_interruptions_on_entry(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, entry_behavior: Option<EntryBehavior>, allow_interruptions_on_entry: bool) -> Self {
        Self::OverrideAgent { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, entry_behavior, allow_interruptions_on_entry: Some(allow_interruptions_on_entry) }
    }

    pub fn phone_number_with_custom_sip_headers(custom_sip_headers: Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers: Some(custom_sip_headers), transfer_destination, transfer_type, sip_refer_play_dialtone, uui, post_dial_digits, label, position, edge_order, provider_configs }
    }

    pub fn phone_number_with_transfer_type(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: TransferTypeEnum, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type: Some(transfer_type), sip_refer_play_dialtone, uui, post_dial_digits, label, position, edge_order, provider_configs }
    }

    pub fn phone_number_with_sip_refer_play_dialtone(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: bool, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone: Some(sip_refer_play_dialtone), uui, post_dial_digits, label, position, edge_order, provider_configs }
    }

    pub fn phone_number_with_uui(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: UuiTransferConfig, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone, uui: Some(uui), post_dial_digits, label, position, edge_order, provider_configs }
    }

    pub fn phone_number_with_post_dial_digits(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: WorkflowPhoneNumberNodeModelInputPostDialDigits, label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone, uui, post_dial_digits: Some(post_dial_digits), label, position, edge_order, provider_configs }
    }

    pub fn phone_number_with_label(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone, uui, post_dial_digits, label: Some(label), position, edge_order, provider_configs }
    }

    pub fn phone_number_with_position(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone, uui, post_dial_digits, label, position: Some(position), edge_order, provider_configs }
    }

    pub fn phone_number_with_edge_order(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>, provider_configs: Option<Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone, uui, post_dial_digits, label, position, edge_order: Some(edge_order), provider_configs }
    }

    pub fn phone_number_with_provider_configs(custom_sip_headers: Option<Vec<WorkflowPhoneNumberNodeModelInputCustomSipHeadersItem>>, transfer_destination: WorkflowPhoneNumberNodeModelInputTransferDestination, transfer_type: Option<TransferTypeEnum>, sip_refer_play_dialtone: Option<bool>, uui: Option<UuiTransferConfig>, post_dial_digits: Option<WorkflowPhoneNumberNodeModelInputPostDialDigits>, label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, provider_configs: Vec<WorkflowPhoneNumberNodeModelInputProviderConfigsItem>) -> Self {
        Self::PhoneNumber { custom_sip_headers, transfer_destination, transfer_type, sip_refer_play_dialtone, uui, post_dial_digits, label, position, edge_order, provider_configs: Some(provider_configs) }
    }

    pub fn say_with_position(label: String, position: PositionInput, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position: Some(position), edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, message, wait_for_speech_completion, wait_for_user_response }
    }

    pub fn say_with_edge_order(label: String, position: Option<PositionInput>, edge_order: Vec<String>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position, edge_order: Some(edge_order), conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, message, wait_for_speech_completion, wait_for_user_response }
    }

    pub fn say_with_conversation_config(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: ConversationalConfigApiModelWorkflowOverrideInput, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position, edge_order, conversation_config: Some(conversation_config), additional_prompt, additional_knowledge_base, additional_tool_ids, message, wait_for_speech_completion, wait_for_user_response }
    }

    pub fn say_with_additional_prompt(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: String, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position, edge_order, conversation_config, additional_prompt: Some(additional_prompt), additional_knowledge_base, additional_tool_ids, message, wait_for_speech_completion, wait_for_user_response }
    }

    pub fn say_with_additional_knowledge_base(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Vec<KnowledgeBaseLocator>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base: Some(additional_knowledge_base), additional_tool_ids, message, wait_for_speech_completion, wait_for_user_response }
    }

    pub fn say_with_additional_tool_ids(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Vec<String>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids: Some(additional_tool_ids), message, wait_for_speech_completion, wait_for_user_response }
    }

    pub fn say_with_wait_for_speech_completion(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: bool, wait_for_user_response: Option<bool>) -> Self {
        Self::Say { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, message, wait_for_speech_completion: Some(wait_for_speech_completion), wait_for_user_response }
    }

    pub fn say_with_wait_for_user_response(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, conversation_config: Option<ConversationalConfigApiModelWorkflowOverrideInput>, additional_prompt: Option<String>, additional_knowledge_base: Option<Vec<KnowledgeBaseLocator>>, additional_tool_ids: Option<Vec<String>>, message: WorkflowSayNodeModelInputMessage, wait_for_speech_completion: Option<bool>, wait_for_user_response: bool) -> Self {
        Self::Say { label, position, edge_order, conversation_config, additional_prompt, additional_knowledge_base, additional_tool_ids, message, wait_for_speech_completion, wait_for_user_response: Some(wait_for_user_response) }
    }

    pub fn standalone_agent_with_label(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label: Some(label), position, edge_order, agent_id, branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_position(label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position: Some(position), edge_order, agent_id, branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_edge_order(label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order: Some(edge_order), agent_id, branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_agent_id(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: String, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id: Some(agent_id), branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_branch_id(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: String, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id: Some(branch_id), node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_node_id(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: String, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id, node_id: Some(node_id), delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_delay_ms(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: i64, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id, node_id, delay_ms: Some(delay_ms), transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_transfer_message(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: String, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id, node_id, delay_ms, transfer_message: Some(transfer_message), enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_enable_transferred_agent_first_message(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: bool, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message: Some(enable_transferred_agent_first_message), preserve_client_tts_overrides, preserve_voice_settings }
    }

    pub fn standalone_agent_with_preserve_client_tts_overrides(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: bool, preserve_voice_settings: Option<bool>) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides: Some(preserve_client_tts_overrides), preserve_voice_settings }
    }

    pub fn standalone_agent_with_preserve_voice_settings(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, agent_id: Option<String>, branch_id: Option<String>, node_id: Option<String>, delay_ms: Option<i64>, transfer_message: Option<String>, enable_transferred_agent_first_message: Option<bool>, preserve_client_tts_overrides: Option<bool>, preserve_voice_settings: bool) -> Self {
        Self::StandaloneAgent { label, position, edge_order, agent_id, branch_id, node_id, delay_ms, transfer_message, enable_transferred_agent_first_message, preserve_client_tts_overrides, preserve_voice_settings: Some(preserve_voice_settings) }
    }

    pub fn start_with_label(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>) -> Self {
        Self::Start { label: Some(label), position, edge_order }
    }

    pub fn start_with_position(label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>) -> Self {
        Self::Start { label, position: Some(position), edge_order }
    }

    pub fn start_with_edge_order(label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>) -> Self {
        Self::Start { label, position, edge_order: Some(edge_order) }
    }

    pub fn start_procedure_with_label(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, procedure_id: String) -> Self {
        Self::StartProcedure { label: Some(label), position, edge_order, procedure_id }
    }

    pub fn start_procedure_with_position(label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>, procedure_id: String) -> Self {
        Self::StartProcedure { label, position: Some(position), edge_order, procedure_id }
    }

    pub fn start_procedure_with_edge_order(label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>, procedure_id: String) -> Self {
        Self::StartProcedure { label, position, edge_order: Some(edge_order), procedure_id }
    }

    pub fn tool_with_label(label: String, position: Option<PositionInput>, edge_order: Option<Vec<String>>, tools: Option<Vec<WorkflowToolLocator>>) -> Self {
        Self::Tool { label: Some(label), position, edge_order, tools }
    }

    pub fn tool_with_position(label: Option<String>, position: PositionInput, edge_order: Option<Vec<String>>, tools: Option<Vec<WorkflowToolLocator>>) -> Self {
        Self::Tool { label, position: Some(position), edge_order, tools }
    }

    pub fn tool_with_edge_order(label: Option<String>, position: Option<PositionInput>, edge_order: Vec<String>, tools: Option<Vec<WorkflowToolLocator>>) -> Self {
        Self::Tool { label, position, edge_order: Some(edge_order), tools }
    }

    pub fn tool_with_tools(label: Option<String>, position: Option<PositionInput>, edge_order: Option<Vec<String>>, tools: Vec<WorkflowToolLocator>) -> Self {
        Self::Tool { label, position, edge_order, tools: Some(tools) }
    }

    pub fn update_state_with_position(label: String, position: PositionInput, edge_order: Option<Vec<String>>, updates: Vec<WorkflowStateUpdateInput>) -> Self {
        Self::UpdateState { label, position: Some(position), edge_order, updates }
    }

    pub fn update_state_with_edge_order(label: String, position: Option<PositionInput>, edge_order: Vec<String>, updates: Vec<WorkflowStateUpdateInput>) -> Self {
        Self::UpdateState { label, position, edge_order: Some(edge_order), updates }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
