use nsh_base::{input, nav_page, nav_stack, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;
use nsh_longbridge::{ButtonVariant, Input as LongbridgeInput, input as lb_input};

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
                            .child(nsh_longbridge::input().placeholder("Enter a username...")),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("First name"))
                            .child(nsh_longbridge::input().placeholder("Your first name...")),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Last name"))
                            .child(nsh_longbridge::input().placeholder("Your last name...")),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap_2()
                            .child(nsh_longbridge::label().child("Password"))
                            .child(
                                nsh_longbridge::input()
                                    .placeholder("Enter a strong password...")
                                    .masked(true),
                            ),
                    )
                    .child(
                        view().flex_col().gap_2().child(
                            nsh_longbridge::button()
                                .on_press(move |_: &nsh_longbridge::PressEvent| {
                                    /*routes.update(|r| {
                                        r.push(Route::Register);
                                    });*/
                                })
                                .child("Create the account"),
                        ),
                    ),
            ),
    )
}
