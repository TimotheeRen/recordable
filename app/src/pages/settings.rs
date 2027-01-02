use nsh_base::nav_page;
use nsh_base::theme;
use nsh_core::prelude::*;
use nsh_longbridge::ButtonVariant;
use nsh_longbridge::Size;
use nsh_longbridge::ToastKind;
use nsh_longbridge::alert_dialog_description;
use nsh_longbridge::alert_dialog_footer;
use nsh_longbridge::alert_dialog_title;
use nsh_longbridge::toast;
use nsh_secure_storage::CallOptions;
use nsh_secure_storage::SecureStorage;
use nsh_secure_storage::SecureStorageOptions;

use crate::API_URL;

pub fn settings() -> NavPage {
    nav_page()
        .title("Settings")
        .child(nsh_longbridge::toaster())
        .p_4()
        .bg(theme().background)
        .flex_col()
        .gap_8()
        .animation(ScreenAnimation::Fade)
        .child(
            nsh_longbridge::alert_dialog()
                .trigger(
                    nsh_longbridge::button()
                        .variant(ButtonVariant::Destructive)
                        .text_center()
                        .child("Delete account"),
                )
                .child(
                    nsh_longbridge::alert_dialog_content()
                        .size(Size::Sm)
                        .child(
                            nsh_longbridge::alert_dialog_header()
                                .child(alert_dialog_title().child("Delete your account?"))
                                .child(
                                    alert_dialog_description()
                                        .child("This action is irreversible."),
                                ),
                        )
                        .child(
                            alert_dialog_footer()
                                .child(nsh_longbridge::alert_dialog_cancel().child("Cancel"))
                                .child(
                                    nsh_longbridge::alert_dialog_action()
                                        .variant(ButtonVariant::Destructive)
                                        .child("Delete")
                                        .on_press(move |_: &nsh_longbridge::PressEvent| {
                                            spawn(async move { delete_account().await });
                                        }),
                                ),
                        ),
                ),
        )
}

async fn delete_account() -> Result<(), Box<dyn std::error::Error>> {
    let storage = SecureStorage::new(SecureStorageOptions::default());
    let access_token = storage
        .read("access_token", &CallOptions::default())
        .await
        .unwrap()
        .unwrap()
        .to_string();
    let request = HttpRequest::new("DELETE", format!("{}/user", API_URL.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {access_token}"));
    let response = fetch(request).await?;

    if !response.ok() {
        toast(format!("HTTP error: {}", response.status()))
            .kind(ToastKind::Error)
            .show();
    } else {
        toast("Goodbye.").kind(ToastKind::Success).show();
    }

    Ok(())
}
