mod pages;

use aws_config::{BehaviorVersion, Region};
use aws_sdk_cognitoidentityprovider::Client;
use nsh_base::{nav_stack, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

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
}

#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").content(auth)
}

async fn aws_client() -> Client {
    let config = aws_config::defaults(BehaviorVersion::latest())
        .no_credentials()
        .region(Region::new("eu-west-3"))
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
            };
            page.on_dismiss(move || routes.update(|r| r.truncate(index.get_untracked())))
        },
    ))
}
