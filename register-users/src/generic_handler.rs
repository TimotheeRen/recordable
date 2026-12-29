use std::{collections::HashMap, env};

use aws_config::{BehaviorVersion, Region};
use lambda_runtime::{tracing::info, Error, LambdaEvent};
use serde::{Deserialize, Serialize};
use serde_json::from_str;
use sqlx::{query, Pool, Postgres};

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

#[derive(Deserialize)]
struct DbCredentials {
    username: String,
    password: String,
}

pub(crate) async fn function_handler(event: LambdaEvent<Event>) -> Result<Event, Error> {
    info!("Initialization the function...");

    let db_host: &String = &env::var("DB_HOST").unwrap();
    let db_port: &String = &env::var("DB_PORT").unwrap();
    let db_name: &String = &env::var("DB_NAME").unwrap();
    let db_secret_arn: &String = &env::var("DB_SECRET_ARN").unwrap();

    let config = aws_config::defaults(BehaviorVersion::latest()).load().await;

    let secret_manager = aws_sdk_secretsmanager::Client::new(&config);

    info!("Fetching the secret...");

    let secret_output = secret_manager
        .get_secret_value()
        .secret_id(db_secret_arn)
        .send()
        .await
        .unwrap();

    let db_credentials = secret_output.secret_string.ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "Can't retreave the secret")
    })?;

    let db_password_raw: DbCredentials = from_str(&db_credentials)?;

    let db_password = percent_encoding::utf8_percent_encode(
        &db_password_raw.password,
        percent_encoding::NON_ALPHANUMERIC,
    );

    let db_url = format!(
        "postgres://postgres:{}@{}:{}/{}?sslmode=require",
        db_password, db_host, db_port, db_name
    );

    info!("Extracting the payload...");

    let email = event
        .payload
        .request
        .user_attributes
        .get("email")
        .ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Missing email attribute")
        })?;

    info!("Attempting to connect to the DB...");

    info!("[PURELY EXPERIMENTAL] DB URL: {}", db_url);

    let pool: Pool<Postgres> = Pool::connect(&db_url).await.map_err(|e| {
        eprintln!("Error while connecting to the DB: {e}");
        e
    })?;

    info!("DB pool successfully created.");

    query("INSERT INTO users VALUES ('username', 'visitor', 5)")
        .execute(&pool)
        .await;

    info!("New user created.");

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
