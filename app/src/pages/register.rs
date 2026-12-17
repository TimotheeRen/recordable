use aws_sdk_cognitoidentityprovider::types::AttributeType;
use aws_sdk_cognitoidentityprovider::{Client, operation::sign_up::SignUpError};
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
                                                ).await {
                                                    Ok(()) => {
                                                        toast("Account created! Please check your email.")
                                                            .kind(ToastKind::Success)
                                                            .show();
                                                    }

                                                    // Username already exists
                                                    Err(err) if err.is_username_exists_exception() => {
                                                        toast("This username is already taken.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Invalid password
                                                    Err(err) if err.is_invalid_password_exception() => {
                                                        toast("Your password does not meet the security requirements.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Invalid email or parameters
                                                    Err(err) if err.is_invalid_parameter_exception() => {
                                                        toast("Invalid email address or registration information.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Registration not authorized
                                                    Err(err) if err.is_not_authorized_exception() => {
                                                        toast("Registration is not authorized.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Verification email delivery failure
                                                    Err(err) if err.is_code_delivery_failure_exception() => {
                                                        toast("Unable to send verification code. Please try again later.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Rate limits
                                                    Err(err) if err.is_too_many_requests_exception()
                                                        || err.is_limit_exceeded_exception() =>
                                                    {
                                                        toast("Too many requests. Please try again later.")
                                                            .kind(ToastKind::Error)
                                                    .show();
                                                    }

                                                    // AWS WAF restrictions
                                                    Err(err) if err.is_forbidden_exception() => {
                                                        toast("Registration temporarily blocked.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // AWS configuration errors
                                                    Err(err) if err.is_operation_not_enabled_exception()
                                                        || err.is_resource_not_found_exception()
                                                        || err.is_invalid_email_role_access_policy_exception()
                                                        || err.is_invalid_sms_role_access_policy_exception()
                                                        || err.is_invalid_sms_role_trust_relationship_exception() =>
                                                    {
                                                        eprintln!("Cognito configuration error: {err:?}");

                                                        toast("Authentication service configuration error.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Cognito Lambda trigger errors
                                                    Err(err) if err.is_unexpected_lambda_exception()
                                                        || err.is_invalid_lambda_response_exception()
                                                        || err.is_user_lambda_validation_exception() =>
                                                    {
                                                        eprintln!("Cognito Lambda error: {err:?}");

                                                        toast("Registration service error.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Internal AWS error
                                                    Err(err) if err.is_internal_error_exception() => {
                                                        eprintln!("Cognito internal error: {err:?}");

                                                        toast("Server error. Please try again later.")
                                                            .kind(ToastKind::Error)
                                                            .show();
                                                    }

                                                    // Unknown or future errors
                                                    Err(err) => {
                                                        eprintln!("Unexpected Cognito signup error: {err:?}");

                                    toast("An unexpected error occurred.")
                                        .kind(ToastKind::Error)
                                        .show();
                                }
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
) -> Result<(), SignUpError> {
    client
        .sign_up()
        .client_id(client_id)
        .username(username)
        .password(password)
        .user_attributes(
            AttributeType::builder()
                .name("email")
                .value(email)
                .build()
                .map_err(SignUpError::unhandled)?,
        )
        .send()
        .await
        .map_err(|err| err.into_service_error())?;

    Ok(())
}
