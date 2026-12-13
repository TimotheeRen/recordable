use aws_sdk_cognitoidentityprovider::Client;
use aws_sdk_cognitoidentityprovider::types::AttributeType;
use nsh_base::nav_page;
use nsh_core::prelude::*;

use crate::{JAKARTA, Route, aws_client};

pub fn register(routes: Signal<Vec<Route>>) -> NavPage {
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
