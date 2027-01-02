use std::env;

use aws_config::BehaviorVersion;
use lambda_http::{tracing::info, Body, Error, Request, Response};
use serde::Deserialize;
use serde_json::from_str;
use sqlx::{query, Pool, Postgres};

#[derive(Deserialize)]
struct DbCredentials {
    username: String,
    password: String,
}

pub(crate) async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    let access_token = match event
        .headers()
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
    {
        Some(token) => token,
        _ => {
            return Ok(Response::builder()
                .status(401)
                .body(Body::Empty)
                .map_err(Box::new)?);
        }
    };

    let config = aws_config::defaults(BehaviorVersion::latest()).load().await;

    // TODO: Move the pool creation line here

    let client = aws_sdk_cognitoidentityprovider::Client::new(&config);

    let user = client.get_user().access_token(access_token).send().await?;

    let username = user.username();

    client
        .delete_user()
        .access_token(access_token)
        .send()
        .await
        .unwrap();

    let db_host: &String = &env::var("DB_HOST").unwrap();
    let db_port: &String = &env::var("DB_PORT").unwrap();
    let db_name: &String = &env::var("DB_NAME").unwrap();
    let db_secret_arn: &String = &env::var("DB_SECRET_ARN").unwrap();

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

    let pool: Pool<Postgres> = Pool::connect(&db_url).await.map_err(|e| {
        eprintln!("Error while connecting to the DB: {e}");
        e
    })?;

    info!("DB pool successfully created.");

    query("DELETE FROM users where username = $1")
        .bind(&username)
        .execute(&pool)
        .await
        .unwrap();

    info!("User deleted.");

    let resp = Response::builder()
        .status(200)
        .header("content-type", "text/html")
        .body(Body::Empty)
        .map_err(Box::new)?;
    Ok(resp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambda_http::{Request, RequestExt};
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_generic_http_handler() {
        // TODO: Add integration test with Amazon Bedrock AgentCore
    }
}
