mod languages;
mod pages;
mod utils;
use aws_config::{BehaviorVersion, Region};
use aws_sdk_cognitoidentity::config::SharedHttpClient;
use aws_sdk_cognitoidentityprovider::Client;
use aws_smithy_http_client::{
    Builder as HttpClientBuilder,
    tls::{self, TlsContext, TrustStore, rustls_provider::CryptoMode},
};
use nsh_base::{nav_stack, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;
use nsh_secure_storage::{CallOptions, SecureStorage, SecureStorageOptions};

use crate::pages::dashboard::{app_bar, dashboard};
use crate::pages::login::login;
use crate::pages::register::register;
use crate::pages::{checking::checking, metrics::metrics, settings::settings};

#[native_module("app/native")]
fn native(registry: &mut Registry) {
    registry.assets(assets!());
    registry.register::<App>();
}

#[derive(Debug, Clone, PartialEq)]
enum Route {
    Login,
    Register,
    Dashboard,
    Checking,
    Metrics,
    Settings,
}

#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").content(auth)
}

const APP_CLIENT_ID: &str = "2a9dsuotmr59ilc1rf8trr8401";
const API_URL: &str = "https://yeawuyq5n8.execute-api.eu-west-3.amazonaws.com";

pub(crate) fn aws_http_client() -> SharedHttpClient {
    let trust_store = {
        #[cfg(target_os = "android")]
        {
            TrustStore::empty()
                .with_pem_certificate(include_bytes!("../certs/AmazonRootCA1.pem").to_vec())
        }

        #[cfg(not(target_os = "android"))]
        {
            TrustStore::default()
        }
    };

    let tls_context = TlsContext::builder()
        .with_trust_store(trust_store)
        .build()
        .expect("Invalid TLS configuration");

    HttpClientBuilder::new()
        .tls_provider(tls::Provider::Rustls(CryptoMode::AwsLc))
        .tls_context(tls_context)
        .build_https()
}

async fn aws_client() -> Client {
    use aws_smithy_http_client::{
        Builder,
        tls::{self, TlsContext, TrustStore, rustls_provider::CryptoMode},
    };

    let config = aws_config::defaults(BehaviorVersion::latest())
        .no_credentials()
        .region(Region::new("eu-west-3"))
        .http_client(aws_http_client())
        .load()
        .await;

    Client::new(&config)
}

const JAKARTA: FontAsset = asset!("fonts/PlusJakartaSans-Regular.ttf");

fn auth() -> impl IntoElement {
    let routes = signal(vec![Route::Checking]);
    let selected_tab = signal(0u32);

    spawn(async move {
        let storage = SecureStorage::new(SecureStorageOptions::default());
        let client = aws_client().await;

        let next_route = match storage.read("access_token", &CallOptions::default()).await {
            Ok(Some(token)) => match client
                .get_user()
                .access_token(token.to_string())
                .send()
                .await
            {
                Ok(_) => Route::Dashboard,
                Err(err) => {
                    eprintln!("Invalid Session: {err:?}");
                    Route::Login
                }
            },
            _ => Route::Login,
        };

        let index = match &next_route {
            Route::Dashboard => 0,
            Route::Metrics => 1,
            Route::Settings => 2,
            _ => 0,
        };

        selected_tab.set(index);
        routes.set(vec![next_route]);
    });

    view()
        .flex_1()
        .bg(theme().background)
        .child(nav_stack().flex_1().bg(theme().background).child(each(
            move || routes.get(),
            |route: &Route| format!("{route:?}"),
            move |route, index| {
                let page = match route.get_untracked() {
                    Route::Login => login(routes),
                    Route::Register => register(),
                    Route::Checking => checking(),
                    Route::Dashboard => dashboard(),
                    Route::Metrics => metrics(),
                    Route::Settings => settings(),
                };

                page.on_dismiss(move || routes.update(|r| r.truncate(index.get_untracked())))
            },
        )))
        .child(when(
            move || {
                routes.with(|r| {
                    r.iter().any(|route| {
                        matches!(route, Route::Dashboard | Route::Metrics | Route::Settings)
                    })
                })
            },
            move || app_bar(routes, selected_tab),
        ))
}
