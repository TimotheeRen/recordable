use aws_sdk_cognitoidentityprovider::Client;
use aws_sdk_cognitoidentityprovider::types::AttributeType;
use nsh_base::{nav_page, theme};
use nsh_core::prelude::*;
use nsh_longbridge::{
    Icon,
    IconName::{Check, X},
    ToastKind, toast,
};

use crate::{JAKARTA, Route, aws_client};

pub fn register(routes: Signal<Vec<Route>>) -> NavPage {
    let username = signal(String::new());
    let email = signal(String::new());
    let password = signal(String::new());

    nav_page().p_12().child(
        view()
            .child(nsh_longbridge::toaster())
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
                                view()
                                    .pl_2()
                                    .child(requirements(
                                        "Contains at least 8 caracters".to_string(),
                                        password,
                                        |p| p.chars().count() >= 8,
                                    ))
                                    .child(requirements(
                                        "Contains at least 1 number".to_string(),
                                        password,
                                        |p| p.chars().any(|c| c.is_ascii_digit()),
                                    ))
                                    .child(requirements(
                                        "Contains at least 1 special character".to_string(),
                                        password,
                                        |p| p.chars().any(|c| c.is_ascii_punctuation()),
                                    ))
                                    .child(requirements(
                                        "Contains at least 1 uppercase letter".to_string(),
                                        password,
                                        |p| p.chars().any(|c| c.is_ascii_uppercase()),
                                    ))
                                    .child(requirements(
                                        "Contains at least 1 lowercase letter".to_string(),
                                        password,
                                        |p| p.chars().any(|c| c.is_ascii_lowercase()),
                                    )),
                            )
                            .child(
                                nsh_longbridge::button()
                                    .mt_2()
                                    .disabled(move || !password_is_valid(&password.get()))
                                    .on_press(move |_: &nsh_longbridge::PressEvent| {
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
                                                Ok(()) => toast("Account created !")
                                                    .kind(ToastKind::Success)
                                                    .show(),
                                                e => toast(format!(
                                                    "Cannot create the account: {:?}",
                                                    e
                                                ))
                                                .kind(ToastKind::Error)
                                                .show(),
                                            }
                                        });
                                    })
                                    .child("Create the account"),
                            ),
                    ),
            ),
    )
}

fn requirements(title: String, password: Signal<String>, predicate: fn(&str) -> bool) -> View {
    view()
        .flex_row()
        .gap_1()
        .items_center()
        .child(
            nsh_longbridge::icon()
                .name(move || if predicate(&password.get()) { Check } else { X })
                .text_color(move || {
                    if predicate(&password.get()) {
                        theme().primary
                    } else {
                        theme().muted_foreground
                    }
                }),
        )
        .child(text(title).text_color(move || {
            if predicate(&password.get()) {
                theme().primary
            } else {
                theme().muted_foreground
            }
        }))
}

fn password_is_valid(password: &str) -> bool {
    password.chars().count() >= 8
        && password.chars().any(|c| c.is_ascii_digit())
        && password.chars().any(|c| c.is_ascii_punctuation())
        && password.chars().any(|c| c.is_ascii_uppercase())
        && password.chars().any(|c| c.is_ascii_lowercase())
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
