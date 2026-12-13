use nsh_base::nav_page;
use nsh_core::prelude::*;
use nsh_longbridge::ButtonVariant;

use crate::{JAKARTA, Route};

pub fn login(routes: Signal<Vec<Route>>) -> NavPage {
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
