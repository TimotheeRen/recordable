use std::error::Error;

use aws_config::{BehaviorVersion, Region};
use aws_sdk_cognitoidentityprovider::Client;
use aws_sdk_cognitoidentityprovider::types::AttributeType;
use nsh_base::{nav_page, nav_stack, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;
use nsh_longbridge::ButtonVariant;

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

fn login(routes: Signal<Vec<Route>>) -> NavPage {
    nav_page().p_12().child(
        view()
            .flex_col()
            .gap_8()
            .child(
                text("Sign in")
                    .text_color(rgb(0xffffff))
                    .text_4xl()
                    .font_family(JAKARTA.family)
                    .font_weight(FontWeight::BOLD),
            )
            .child(
                view()
                    .flex_col()
                    .gap_4()
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Username"))
                            .child(nsh_longbridge::input().placeholder("Enter your username...")),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Password"))
                            .child(
                                nsh_longbridge::input()
                                    .placeholder("Enter your password...")
                                    .masked(true),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::button().child("Login in"))
                            .child(
                                nsh_longbridge::button()
                                    .on_press(move |_: &nsh_longbridge::PressEvent| {
                                        routes.update(|r| {
                                            r.push(Route::Register);
                                        });
                                    })
                                    .child("Create an account")
                                    .variant(ButtonVariant::Outline),
                            ),
                    ),
            ),
    )
}

fn register(routes: Signal<Vec<Route>>) -> NavPage {
    let username = signal(String::new());
    let email = signal(String::new());
    let password = signal(String::new());

    nav_page().p_12().child(
        view()
            .flex_col()
            .gap_8()
            .child(
                text("Register")
                    .text_color(rgb(0xffffff))
                    .text_4xl()
                    .font_family(JAKARTA.family)
                    .font_weight(FontWeight::BOLD),
            )
            .child(
                view()
                    .flex_col()
                    .gap_4()
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Username"))
                            .child(
                                nsh_longbridge::input()
                                    .placeholder("Enter a username...")
                                    .on_change(move |text: &String| username.set(text.to_string())),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Email"))
                            .child(
                                nsh_longbridge::input()
                                    .placeholder("Your email address...")
                                    .on_change(move |text: &String| email.set(text.to_string())),
                            )
                            .child(
                                view()
                                    .flex_col()
                                    .gap_2()
                                    .child(nsh_longbridge::label().child("Password"))
                                    .child(
                                        nsh_longbridge::input()
                                            .placeholder("Enter a strong password...")
                                            .masked(true)
                                            .on_change(move |text: &String| {
                                                password.set(text.to_string())
                                            }),
                                    ),
                            )
                            .child(
                                view().flex_col().gap_2().child(
                                    nsh_longbridge::button()
                                        .on_press(move |_: &nsh_longbridge::PressEvent| {
                                            /*let user =
                                                User::new("user_pool", &username.get(), &password.get());

                                            let client = SrpClient::new(
                                                user,
                                                "7mpasirngrl2n06g8mo2iqhr7i",
                                                Some(""),
                                            );*/
                                            spawn(async move {
                                                match create_user(
                                                    &aws_client().await,
                                                    "7mpasirngrl2n06g8mo2iqhr7i",
                                                    username.get(),
                                                    email.get(),
                                                    password.get(),
                                                )
                                                .await
                                                {
                                                    Ok(()) => {
                                                        println!("Account sucessfully created !")
                                                    }
                                                    _ => println!("Cannot create the account"),
                                                }
                                            });
                                        })
                                        .child("Create the account"),
                                ),
                            ),
                    ),
            ),
    )
}

async fn create_user(
    client: &Client,
    client_id: &str,
    username: String,
    email: String,
    password: String,
) -> Result<(), Box<dyn std::error::Error>> {
    client
        .sign_up()
        .client_id(client_id)
        .username(username)
        .password(password)
        .user_attributes(
            AttributeType::builder()
                .name("email")
                .value(email)
                .build()?,
        )
        .send()
        .await?;

    Ok(())
}
