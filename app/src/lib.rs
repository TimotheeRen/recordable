mod pages;

use aws_config::{BehaviorVersion, Region};
use aws_sdk_cognitoidentityprovider::Client;
use nsh_base::{nav_stack, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

use crate::pages::dashboard::dashboard;
use crate::pages::login::login;
use crate::pages::register::register;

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
}

#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").content(auth)
}

async fn aws_client() -> Client {
    use aws_smithy_http_client::{
        Builder,
        tls::{self, TlsContext, TrustStore, rustls_provider::CryptoMode},
    };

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

    let http_client = Builder::new()
        .tls_provider(tls::Provider::Rustls(CryptoMode::AwsLc))
        .tls_context(tls_context)
        .build_https();

    let config = aws_config::defaults(BehaviorVersion::latest())
        .no_credentials()
        .region(Region::new("eu-west-3"))
        .http_client(http_client)
        .load()
        .await;

    Client::new(&config)
}

const JAKARTA: FontAsset = asset!("fonts/PlusJakartaSans-Regular.ttf");

fn auth() -> NavStack {
    let routes = signal(vec![Route::Login]);
    nav_stack().flex_1().bg(theme().background).child(each(
        move || routes.get(),
        |route: &Route| format!("{route:?}"),
        move |route, index| {
            let page = match route.get_untracked() {
                Route::Login => login(routes),
                Route::Register => register(routes),
                Route::Dashboard => dashboard(routes),
            };
            page.on_dismiss(move || routes.update(|r| r.truncate(index.get_untracked())))
        },
    ))
}
