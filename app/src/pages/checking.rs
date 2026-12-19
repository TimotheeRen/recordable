use nsh_base::nav_page;
use nsh_core::prelude::*;
use nsh_longbridge::spinner;

pub fn checking() -> NavPage {
    nav_page()
        .p_12()
        .child(
            view()
                .flex_1()
                .flex_col()
                .items_center()
                .justify_center()
                .child(spinner()),
        )
        .animation(ScreenAnimation::Fade)
}
