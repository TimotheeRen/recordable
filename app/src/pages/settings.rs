use nsh_base::nav_page;
use nsh_base::theme;
use nsh_core::prelude::*;
use nsh_longbridge::ButtonVariant;

pub fn settings() -> NavPage {
    nav_page()
        .title("Settings")
        .p_4()
        .bg(theme().background)
        .flex_col()
        .gap_8()
        .animation(ScreenAnimation::Fade)
        .child(
            nsh_longbridge::button()
                .variant(ButtonVariant::Destructive)
                .text_center()
                .child("Delete account")
                .on_press(move |_: &nsh_longbridge::PressEvent| {
                    spawn(async move {
                        println!("Deleting account...");
                    });
                }),
        )
}
