use crate::{ApiError, ClientConfig, HttpClient};

pub mod requesters;
pub use requesters::RequestersClient;
pub mod tags;
pub use tags::TagsClient2;
pub mod sla_policies;
pub use sla_policies::SlaPoliciesClient;
pub mod tickets;
pub use tickets::TicketsClient;
pub struct CustomerSupportClient {
    pub http_client: HttpClient,
    pub requesters: RequestersClient,
    pub tags: TagsClient2,
    pub sla_policies: SlaPoliciesClient,
    pub tickets: TicketsClient,
}

impl CustomerSupportClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            requesters: RequestersClient::new(config.clone())?,
            tags: TagsClient2::new(config.clone())?,
            sla_policies: SlaPoliciesClient::new(config.clone())?,
            tickets: TicketsClient::new(config.clone())?,
        })
    }
}
