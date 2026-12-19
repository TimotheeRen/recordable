use nsh_base::nav_page;
use nsh_core::prelude::*;

use crate::{JAKARTA, Route};

pub fn dashboard(routes: Signal<Vec<Route>>) -> NavPage {
    nav_page()
        .p_12()
        .child(
            view()
                .child(nsh_longbridge::toaster())
                .flex_col()
                .gap_8()
                .child(
                    text("Dashboard")
                        .text_color(rgb(0xffffff))
                        .text_4xl()
                        .font_family(JAKARTA.family)
                        .font_weight(FontWeight::BOLD),
                ),
        )
        .animation(ScreenAnimation::Fade)
}
