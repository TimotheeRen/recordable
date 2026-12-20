use aws_sdk_cognitoidentityprovider::{Client, operation::initiate_auth::InitiateAuthError};
use nsh_base::nav_page;
use nsh_core::prelude::*;
use nsh_longbridge::{ButtonVariant, ToastKind, toast};
use nsh_secure_storage::{SecureStorage, SecureStorageOptions, WriteOptions};

use crate::{JAKARTA, Route, aws_client};

pub fn login(routes: Signal<Vec<Route>>) -> NavPage {
    let username = signal(String::new());
    let password = signal(String::new());

    nav_page().p_12().child(
        view()
            .child(nsh_longbridge::toaster())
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
                            .child(
                                nsh_longbridge::input()
                                    .placeholder("Enter your username...")
                                    .on_change(move |text: &String| username.set(text.to_string())),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Password"))
                            .child(
                                nsh_longbridge::input()
                                    .placeholder("Enter your password...")
                                    .masked(true)
                                    .on_change(move |text: &String| password.set(text.to_string())),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::button().child("Login in").on_press(
                                move |_: &nsh_longbridge::PressEvent| {
                                    spawn(async move {
                                        match sign_in(
                                            &aws_client().await,
                                            "7mpasirngrl2n06g8mo2iqhr7i",
                                            username.get(),
                                            password.get(),
                                        ).await {
                                            Ok(()) => {
                                                routes.set(vec![Route::Dashboard]);
                                                toast("Welcome!")
                                                    .kind(ToastKind::Success)
                                                    .show();
                                            }

                                            Err(err) if err.is_not_authorized_exception()
                                                || err.is_user_not_found_exception() =>
                                            {
                                                toast("Incorrect username or password")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_user_not_confirmed_exception() => {
                                                toast("Please verify your email address")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_password_reset_required_exception() => {
                                                toast("Password reset required")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_too_many_requests_exception() => {
                                                toast("Too many attempts. Please try again later")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_forbidden_exception() => {
                                                toast("Access temporarily blocked")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_invalid_parameter_exception()
                                                || err.is_invalid_user_pool_configuration_exception()
                                                || err.is_resource_not_found_exception()
                                                || err.is_unsupported_operation_exception()
                                                || err.is_operation_not_enabled_exception() =>
                                            {
                                                                                    println!("Cognito configuration error: {err:?}");
                                                toast("Authentication configuration error")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_unexpected_lambda_exception()
                                                || err.is_invalid_lambda_response_exception()
                                                || err.is_user_lambda_validation_exception() =>
                                            {
                                                println!("Cognito Lambda error: {err:?}");

                                                toast("Authentication service error")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) if err.is_internal_error_exception() => {
                                                println!("Cognito internal error: {err:?}");

                                                toast("Server error. Please try again later")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }

                                            Err(err) => {
                                                println!("Unexpected Cognito error: {err:?}");

                                                toast("An unexpected error occurred")
                                                    .kind(ToastKind::Error)
                                                    .show();
                                            }
                                        }
                                    });
                                },
                            ))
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

async fn sign_in(
    client: &Client,
    client_id: &str,
    username: String,
    password: String,
) -> Result<(), InitiateAuthError> {
    let output = client
        .initiate_auth()
        .client_id(client_id)
        .auth_flow(aws_sdk_cognitoidentityprovider::types::AuthFlowType::UserPasswordAuth)
        .auth_parameters("USERNAME", username)
        .auth_parameters("PASSWORD", password)
        .send()
        .await
        .map_err(|err| err.into_service_error())?;

    let access_token = output
        .authentication_result()
        .unwrap()
        .access_token()
        .unwrap();

    let identity_token = output.authentication_result().unwrap().id_token().unwrap();

    let storage = SecureStorage::new(SecureStorageOptions::default());

    storage
        .write("access_token", Some(access_token), &WriteOptions::default())
        .await
        .unwrap();

    storage
        .write(
            "identity_token",
            Some(identity_token),
            &WriteOptions::default(),
        )
        .await
        .unwrap();

    Ok(())
}
