use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BranchesClient {
    pub http_client: HttpClient,
}

impl BranchesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns a list of branches an agent has
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `include_archived` - Whether archived branches should be included
    /// * `limit` - How many results at most should be returned
    /// * `page` - Page number, starting at 1. Each page holds up to `limit` branches, and `meta.total` in the response is the number of branches across all pages.
    /// * `include_commit_status` - Whether to compute how far each branch has diverged from its base branch: the branch it was created from, or the branch it is kept in sync with while `auto_rebase` is on (commits_ahead/commits_behind). This walks the version DAG of every branch, so it is slow on agents with long histories and is off by default, leaving those fields null.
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
    ///         .branches
    ///         .list(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &AgentsBranchesListQueryRequest {
    ///                 include_archived: Some(true),
    ///                 limit: Some(1),
    ///                 page: Some(1),
    ///                 include_commit_status: Some(true),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        agent_id: &str,
        request: &AgentsBranchesListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListResponseAgentBranchSummary, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/convai/agents/{}/branches", agent_id),
                None,
                QueryBuilder::new()
                    .bool("include_archived", request.include_archived.clone())
                    .int("limit", request.limit.clone())
                    .int("page", request.page.clone())
                    .bool(
                        "include_commit_status",
                        request.include_commit_status.clone(),
                    )
                    .build(),
                options,
            )
            .await
    }

    /// Create a new branch from a given version of any branch
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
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
    ///         .branches
    ///         .create(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &BodyCreateANewBranchV1ConvaiAgentsAgentIdBranchesPost {
    ///                 parent_version_id: "parent_version_id".to_string(),
    ///                 name: "name".to_string(),
    ///                 description: "description".to_string(),
    ///                 conversation_config: None,
    ///                 platform_settings: None,
    ///                 workflow: None,
    ///                 include_draft: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        agent_id: &str,
        request: &BodyCreateANewBranchV1ConvaiAgentsAgentIdBranchesPost,
        options: Option<RequestOptions>,
    ) -> Result<CreateAgentBranchResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/convai/agents/{}/branches", agent_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get information about a single agent branch
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `branch_id` - Unique identifier for the branch.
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
    ///         .branches
    ///         .get(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &"agtbranch_0901k4aafjxxfxt93gd841r7tv5t".to_string(),
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        agent_id: &str,
        branch_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AgentBranchResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/convai/agents/{}/branches/{}", agent_id, branch_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update agent branch properties such as name, description, archiving status, protection level, auto-rebase, and the branch it is kept in sync with
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `branch_id` - Unique identifier for the branch.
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
    ///         .branches
    ///         .update(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &"agtbranch_0901k4aafjxxfxt93gd841r7tv5t".to_string(),
    ///             &BodyUpdateAgentBranchV1ConvaiAgentsAgentIdBranchesBranchIdPatch {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        agent_id: &str,
        branch_id: &str,
        request: &BodyUpdateAgentBranchV1ConvaiAgentsAgentIdBranchesBranchIdPatch,
        options: Option<RequestOptions>,
    ) -> Result<AgentBranchResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/convai/agents/{}/branches/{}", agent_id, branch_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns the result of merging the source branch into the target branch without performing the merge. When `conflicts` is not empty, the merge itself is rejected unless `conflict_resolutions` settles every conflict or `force` is set; until then the returned configuration shows one side of each conflict only as a placeholder.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `source_branch_id` - Unique identifier for the source branch to merge from.
    /// * `target_branch_id` - The ID of the target branch to merge into.
    /// * `force` - When true, the preview keeps the source branch's value for every conflict, as a merge with `force` does. Without it, a merge with conflicts needs `conflict_resolutions`.
    /// * `include_procedure_generated_workflow_elements` - Whether to include the workflow nodes and edges generated from structured procedures. When false, the workflow contains only authored elements.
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
    ///         .branches
    ///         .preview_merge(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &"agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(),
    ///             &PreviewMergeQueryRequest {
    ///                 target_branch_id: "agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(),
    ///                 force: Some(true),
    ///                 include_procedure_generated_workflow_elements: Some(true),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn preview_merge(
        &self,
        agent_id: &str,
        source_branch_id: &str,
        request: &PreviewMergeQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<MergePreviewResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v1/convai/agents/{}/branches/{}/merge-preview",
                    agent_id, source_branch_id
                ),
                None,
                QueryBuilder::new()
                    .string("target_branch_id", request.target_branch_id.clone())
                    .bool("force", request.force.clone())
                    .bool(
                        "include_procedure_generated_workflow_elements",
                        request
                            .include_procedure_generated_workflow_elements
                            .clone(),
                    )
                    .build(),
                options,
            )
            .await
    }

    /// Merge a branch into a target branch. If both branches changed the same field, the merge returns 409 unless `conflict_resolutions` settles every conflict the merge preview reports, or `force` is set.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `source_branch_id` - Unique identifier for the source branch to merge from.
    /// * `target_branch_id` - The ID of the target branch to merge into.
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
    ///     client.agents.branches.merge(&"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(), &"agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(), &BodyMergeABranchIntoATargetBranchV1ConvaiAgentsAgentIdBranchesSourceBranchIdMergePost {
    ///         target_branch_id: "agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(),
    ///         archive_source_branch: None,
    ///         force: None,
    ///         conflict_resolutions: None,
    ///         source_tip_id: None,
    ///         target_tip_id: None
    ///     }, None).await;
    /// }
    /// ```
    pub async fn merge(
        &self,
        agent_id: &str,
        source_branch_id: &str,
        request: &BodyMergeABranchIntoATargetBranchV1ConvaiAgentsAgentIdBranchesSourceBranchIdMergePost,
        options: Option<RequestOptions>,
    ) -> Result<serde_json::Value, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/convai/agents/{}/branches/{}/merge",
                    agent_id, source_branch_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .string("target_branch_id", request.target_branch_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns the result of pulling changes from a source branch (defaults to main) into the given branch without performing it. When `conflicts` is not empty, the rebase itself is rejected unless `conflict_resolutions` settles every conflict; until then the returned configuration keeps the given branch's side of each conflict.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `branch_id` - Unique identifier for the source branch to merge from.
    /// * `source_branch_id` - The ID of the branch to pull changes from. Defaults to the agent's main branch.
    /// * `include_procedure_generated_workflow_elements` - Whether to include the workflow nodes and edges generated from structured procedures. When false, the workflow contains only authored elements.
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
    ///         .branches
    ///         .preview_rebase(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &"agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(),
    ///             &PreviewRebaseQueryRequest {
    ///                 source_branch_id: Some("source_branch_id".to_string()),
    ///                 include_procedure_generated_workflow_elements: Some(true),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn preview_rebase(
        &self,
        agent_id: &str,
        branch_id: &str,
        request: &PreviewRebaseQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<MergePreviewResponseModel, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "v1/convai/agents/{}/branches/{}/rebase-preview",
                    agent_id, branch_id
                ),
                None,
                QueryBuilder::new()
                    .string("source_branch_id", request.source_branch_id.clone())
                    .bool(
                        "include_procedure_generated_workflow_elements",
                        request
                            .include_procedure_generated_workflow_elements
                            .clone(),
                    )
                    .build(),
                options,
            )
            .await
    }

    /// Pull changes from a source branch (defaults to main) into this branch as a new version. If both branches changed the same field, the rebase returns 409 unless `conflict_resolutions` settles every conflict the rebase preview reports. Callers with only propose access can pull into their own branch from its parent branch (their default source).
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `branch_id` - Unique identifier for the source branch to merge from.
    /// * `source_branch_id` - The ID of the branch to pull changes from. Defaults to the agent's main branch.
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
    ///         .branches
    ///         .rebase(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &"agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(),
    ///             &BodyRebaseABranchOntoMainV1ConvaiAgentsAgentIdBranchesBranchIdRebasePost {
    ///                 source_branch_id: Some("source_branch_id".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn rebase(
        &self,
        agent_id: &str,
        branch_id: &str,
        request: &BodyRebaseABranchOntoMainV1ConvaiAgentsAgentIdBranchesBranchIdRebasePost,
        options: Option<RequestOptions>,
    ) -> Result<serde_json::Value, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/convai/agents/{}/branches/{}/rebase",
                    agent_id, branch_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .string("source_branch_id", request.source_branch_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Commit a new version on the branch with the content of an earlier version of the agent. The request fails with 409 if the branch tip is no longer `expected_tip_version_id`.
    ///
    /// # Arguments
    ///
    /// * `agent_id` - The id of an agent. This is returned on agent creation.
    /// * `branch_id` - Unique identifier for the branch.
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
    ///         .branches
    ///         .revert(
    ///             &"agent_3701k3ttaq12ewp8b7qv5rfyszkz".to_string(),
    ///             &"agtbrch_8901k4t9z5defmb8vh3e9361y7nj".to_string(),
    ///             &BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost {
    ///                 version_id: "agtvrsn_0901k4aafjxxfxt93gd841r7tv5t".to_string(),
    ///                 expected_tip_version_id: "agtvrsn_0901k4aafjxxfxt93gd841r7tv5t".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn revert(
        &self,
        agent_id: &str,
        branch_id: &str,
        request: &BodyRevertABranchToAVersionV1ConvaiAgentsAgentIdBranchesBranchIdRevertPost,
        options: Option<RequestOptions>,
    ) -> Result<serde_json::Value, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v1/convai/agents/{}/branches/{}/revert",
                    agent_id, branch_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
