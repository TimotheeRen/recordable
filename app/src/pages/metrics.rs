use nsh_base::nav_page;
use nsh_base::theme;
use nsh_core::prelude::*;

use crate::Route;

pub fn metrics() -> NavPage {
    nav_page()
        .title("Metrics")
        .p_4()
        .bg(theme().background)
        .flex_col()
        .gap_8()
        .animation(ScreenAnimation::Fade)
}
