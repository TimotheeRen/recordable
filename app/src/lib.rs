use nsh_base::{input, nav_page, nav_stack, theme};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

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
        text("Sign in")
            .text_color(rgb(0xffffff))
            .text_4xl()
            .font_family(JAKARTA.family)
            .font_weight(FontWeight::BOLD),
    )
    /*.child(
        input()
            .placeholder("Username...")
            .text_base()
            .p_3()
            .border_1()
            .rounded_md(),
    )*/
}

fn register(routes: Signal<Vec<Route>>) -> NavPage {
    nav_page()
}
