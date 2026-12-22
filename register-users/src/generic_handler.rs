use std::collections::HashMap;

use lambda_runtime::{tracing::info, Error, LambdaEvent};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Event {
    pub version: Option<String>,
    pub trigger_source: String,
    pub region: String,
    pub user_pool_id: String,
    pub user_name: String,
    pub caller_context: CallerContext,
    pub request: Request,
    pub response: Response,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CallerContext {
    pub aws_sdk_version: String,
    pub client_id: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    pub user_attributes: HashMap<String, String>,

    #[serde(default)]
    pub client_metadata: HashMap<String, String>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Response {}

pub(crate) async fn function_handler(event: LambdaEvent<Event>) -> Result<Event, Error> {
    let email = event
        .payload
        .request
        .user_attributes
        .get("email")
        .ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Missing email attribute")
        })?;
    info!("User's email: {}", email);

    Ok(event.payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambda_runtime::{Context, LambdaEvent};

    #[tokio::test]
    async fn test_generic_handler() {
        /*let event = LambdaEvent::new(
            Request {
                userAttributes: HashMap::new().values().ke,
                clientMetadata: "test".to_string(),
            },
            Context::default(),
        );
        let response = function_handler(event).await.unwrap();*/
        // assert_eq!(response.msg, "Command test.");
    }
}
