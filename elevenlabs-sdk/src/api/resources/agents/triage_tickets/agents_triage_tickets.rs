use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TriageTicketsClient {
    pub http_client: HttpClient,
}

impl TriageTicketsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List an agent's issues, ordered by most recently created first unless sorted by priority. These are issues about the agent's own performance on a conversation (to work on with Architect), not issues an agent opens for end users.
    ///
    /// # Arguments
    ///
    /// * `page_size` - How many agent issues to return. Can not exceed 100.
    /// * `conversation_id` - Filter agent issues by conversation id.
    /// * `status` - Filter agent issues by status.
    /// * `sources` - Filter agent issues by how they were raised (qa, agent, manual). Repeat the parameter to filter by multiple sources.
    /// * `priorities` - Filter agent issues by priority. Repeat the parameter to filter by multiple priorities.
    /// * `sort_by` - Order by most recently created, by priority (most urgent first, then most recently created), by most recently reported (the newest report merged into the agent issue, else its creation), or by report count (most reports merged into the agent issue first, then most recently created).
    /// * `owner_user_id` - Filter agent issues by creator. Use 'agent' for agent-raised issues.
    /// * `assignee_user_id` - Filter agent issues by assignee. Use 'unassigned' for issues with no assignee.
    /// * `label` - Filter agent issues by an exact label.
    /// * `merged_into_issue_id` - Filter agent issues merged into this issue.
    /// * `merged_into_ticket_id` - Deprecated: use `merged_into_issue_id`.
    /// * `search` - Case-insensitive free-text search across the agent issue's title, description, comments, and turn comments.
    /// * `cursor` - Used for fetching next page. Cursor is returned in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .list(
    ///             &"agent_id".to_string(),
    ///             &AgentsTriageTicketsListQueryRequest {
    ///                 page_size: Some(1),
    ///                 conversation_id: Some("conversation_id".to_string()),
    ///                 status: Some(AgentIssueStatus::Open),
    ///                 sources: vec![Some(AgentIssueSource::Qa)],
    ///                 priorities: vec![Some(AgentIssuePriority::Low)],
    ///                 sort_by: Some(AgentIssueSortBy::CreatedAt),
    ///                 owner_user_id: Some("owner_user_id".to_string()),
    ///                 assignee_user_id: Some("assignee_user_id".to_string()),
    ///                 label: Some("label".to_string()),
    ///                 merged_into_issue_id: Some("merged_into_issue_id".to_string()),
    ///                 merged_into_ticket_id: Some("merged_into_ticket_id".to_string()),
    ///                 search: Some("search".to_string()),
    ///                 cursor: Some("cursor".to_string()),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        agent_id: &str,
        request: &AgentsTriageTicketsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAgentIssuesPageResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/convai/agents/{}/triage-tickets", agent_id),
                None,
                QueryBuilder::new()
                    .int("page_size", request.page_size.clone())
                    .string("conversation_id", request.conversation_id.clone())
                    .serialize("status", request.status.clone())
                    .serialize_array("sources", request.sources.clone())
                    .serialize_array("priorities", request.priorities.clone())
                    .serialize("sort_by", request.sort_by.clone())
                    .string("owner_user_id", request.owner_user_id.clone())
                    .string("assignee_user_id", request.assignee_user_id.clone())
                    .string("label", request.label.clone())
                    .string("merged_into_issue_id", request.merged_into_issue_id.clone())
                    .string(
                        "merged_into_ticket_id",
                        request.merged_into_ticket_id.clone(),
                    )
                    .string("search", request.search.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Manually raise a follow-up issue against an agent, not tied to any conversation (for example a task like 'add the KB about X'). Without a title, one is derived from the comment. Requires viewer access to the agent.
    ///
    /// # Arguments
    ///
    /// * `request` - Manual agent issue to create.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .create_manual(
    ///             &"agent_id".to_string(),
    ///             &CreateManualIssueRequestModel {
    ///                 qa_comment: "qa_comment".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_manual(
        &self,
        agent_id: &str,
        request: &CreateManualIssueRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/convai/agents/{}/triage-tickets", agent_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// List agent issues across every agent in the workspace, ordered by most recently created first. Use this to build a workspace-wide view (for example, issues assigned to the caller). Supports the same filters, sorting and search as the per-agent endpoint. Issues for agents the caller cannot access are omitted.
    ///
    /// # Arguments
    ///
    /// * `page_size` - How many agent issues to return. Can not exceed 100.
    /// * `agent_id` - Only issues for this agent.
    /// * `conversation_id` - Filter agent issues by conversation id.
    /// * `status` - Filter agent issues by status.
    /// * `sources` - Filter agent issues by how they were raised (qa, agent, manual). Repeat the parameter to filter by multiple sources.
    /// * `priorities` - Filter agent issues by priority. Repeat the parameter to filter by multiple priorities.
    /// * `sort_by` - Order by most recently created, by priority (most urgent first, then most recently created), by most recently reported (the newest report merged into the agent issue, else its creation), or by report count (most reports merged into the agent issue first, then most recently created).
    /// * `owner_user_id` - Filter agent issues by creator. Use 'agent' for agent-raised issues.
    /// * `assignee_user_id` - Filter agent issues by assignee. Use 'unassigned' for issues with no assignee.
    /// * `label` - Filter agent issues by an exact label.
    /// * `merged_into_issue_id` - Filter agent issues merged into this issue.
    /// * `merged_into_ticket_id` - Deprecated: use `merged_into_issue_id`.
    /// * `search` - Case-insensitive free-text search across the agent issue's title, description, comments, and turn comments.
    /// * `cursor` - Used for fetching next page. Cursor is returned in the response.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .list_for_workspace(
    ///             &AgentsTriageTicketsListForWorkspaceQueryRequest {
    ///                 page_size: Some(1),
    ///                 agent_id: Some("agent_id".to_string()),
    ///                 conversation_id: Some("conversation_id".to_string()),
    ///                 status: Some(AgentIssueStatus::Open),
    ///                 sources: vec![Some(AgentIssueSource::Qa)],
    ///                 priorities: vec![Some(AgentIssuePriority::Low)],
    ///                 sort_by: Some(AgentIssueSortBy::CreatedAt),
    ///                 owner_user_id: Some("owner_user_id".to_string()),
    ///                 assignee_user_id: Some("assignee_user_id".to_string()),
    ///                 label: Some("label".to_string()),
    ///                 merged_into_issue_id: Some("merged_into_issue_id".to_string()),
    ///                 merged_into_ticket_id: Some("merged_into_ticket_id".to_string()),
    ///                 search: Some("search".to_string()),
    ///                 cursor: Some("cursor".to_string()),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_for_workspace(
        &self,
        request: &AgentsTriageTicketsListForWorkspaceQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetAgentIssuesPageResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/convai/triage-tickets",
                None,
                QueryBuilder::new()
                    .int("page_size", request.page_size.clone())
                    .string("agent_id", request.agent_id.clone())
                    .string("conversation_id", request.conversation_id.clone())
                    .serialize("status", request.status.clone())
                    .serialize_array("sources", request.sources.clone())
                    .serialize_array("priorities", request.priorities.clone())
                    .serialize("sort_by", request.sort_by.clone())
                    .string("owner_user_id", request.owner_user_id.clone())
                    .string("assignee_user_id", request.assignee_user_id.clone())
                    .string("label", request.label.clone())
                    .string("merged_into_issue_id", request.merged_into_issue_id.clone())
                    .string(
                        "merged_into_ticket_id",
                        request.merged_into_ticket_id.clone(),
                    )
                    .string("search", request.search.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Raise an issue about an agent's performance on a conversation, to work on with Architect. Provide an overall comment and/or turn-level comments describing what went wrong.
    ///
    /// # Arguments
    ///
    /// * `request` - Agent issue to create.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .create(
    ///             &CreateAgentIssueRequestModel {
    ///                 conversation_id: "conversation_id".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateAgentIssueRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/convai/triage-tickets",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// All non-service-account workspace members, each flagged with whether they currently have at least viewer access to the agent. Members without access are included (not filtered out) so the UI can offer them as an assignee and prompt to grant access first.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .list_assignable_users(&"agent_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn list_assignable_users(
        &self,
        agent_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<AssignableUserResponseModel>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v1/convai/agents/{}/triage-tickets/assignable-users",
                    agent_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Get an agent issue by ID.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .get(&"agentqa_ticket_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        agentqa_ticket_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/convai/triage-tickets/{}", agentqa_ticket_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete an agent issue. Restricted to the issue creator or a workspace admin.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .delete(&"agentqa_ticket_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        agentqa_ticket_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/convai/triage-tickets/{}", agentqa_ticket_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update an agent issue's title, comment, status, priority, labels, and/or assignee. Requires viewer access to the issue's agent.
    ///
    /// # Arguments
    ///
    /// * `request` - Fields to update. Omit a field to leave it unchanged.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .update(
    ///             &"agentqa_ticket_id".to_string(),
    ///             &PatchAgentIssueRequestModel {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        agentqa_ticket_id: &str,
        request: &PatchAgentIssueRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/convai/triage-tickets/{}", agentqa_ticket_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Append a comment discussing how to resolve the agent issue. Requires viewer access to the issue's agent.
    ///
    /// # Arguments
    ///
    /// * `request` - Comment to append.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .add_comment(
    ///             &"agentqa_ticket_id".to_string(),
    ///             &AddIssueCommentRequestModel {
    ///                 comment: "comment".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn add_comment(
        &self,
        agentqa_ticket_id: &str,
        request: &AddIssueCommentRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/convai/triage-tickets/{}/comments", agentqa_ticket_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Merge other open issues of the same agent into this pending, in-progress, or resolved one. Their conversations move onto this issue, its priority is raised to the highest among them, and they are kept with status 'merged'. Requires viewer access to the issue's agent.
    ///
    /// # Arguments
    ///
    /// * `request` - Agent issues to merge into this one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .merge(
    ///             &"agentqa_ticket_id".to_string(),
    ///             &MergeAgentIssuesRequestModel {
    ///                 source_issue_ids: vec!["source_issue_ids".to_string()],
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn merge(
        &self,
        agentqa_ticket_id: &str,
        request: &MergeAgentIssuesRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/convai/triage-tickets/{}/merge", agentqa_ticket_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Append a turn-level comment to an agent issue. Requires viewer access to the issue's agent.
    ///
    /// # Arguments
    ///
    /// * `request` - Turn-level comment to append.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use elevenlabs_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ElevenlabsClient::new(config).expect("Failed to build client");
    ///     client
    ///         .agents
    ///         .triage_tickets
    ///         .add_turn_comment(
    ///             &"agentqa_ticket_id".to_string(),
    ///             &AddTurnCommentRequestModel {
    ///                 turn_index: 1,
    ///                 comment: "comment".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn add_turn_comment(
        &self,
        agentqa_ticket_id: &str,
        request: &AddTurnCommentRequestModel,
        options: Option<RequestOptions>,
    ) -> Result<AgentIssueResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/convai/triage-tickets/{}/turn-comments",
                    agentqa_ticket_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
