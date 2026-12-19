use nsh_base::theme;
use nsh_base::{Theme, nav_page};
use nsh_core::prelude::*;
use nsh_icon_tabler::icon;

use crate::{JAKARTA, Route};

pub fn dashboard(routes: Signal<Vec<Route>>) -> NavPage {
    let recording = signal(false);

    nav_page()
        .title("Dashboard")
        .p_4()
        .bg(theme().background)
        .flex_col()
        .gap_8()
        .child(
            view().child(nsh_longbridge::toaster()).flex_col().gap_8(), /*.child(
                                                                            text("Dashboard")
                                                                                .text_color(rgb(0xffffff))
                                                                                .text_4xl()
                                                                                .font_family(JAKARTA.family)
                                                                                .font_weight(FontWeight::BOLD),
                                                                        ),*/
        )
        .child(
            view().items_center().mt_4().child(
                nsh_longbridge::button()
                    .rounded_full()
                    .size_56()
                    .text_center()
                    .justify_center()
                    .shadow([BoxShadow {
                        offset_x: px(0.0),
                        offset_y: px(0.0),
                        blur: px(24.0),
                        ..BoxShadow::default()
                    }])
                    .shadow_color(theme().primary)
                    .child(
                        icon(move || {
                            if recording.get() {
                                nsh_icon_tabler::Tabler::PlayerPause
                            } else {
                                nsh_icon_tabler::Tabler::PlayerPlay
                            }
                        })
                        .size_28()
                        .text_color(theme().background),
                    )
                    .on_press(move |_: &nsh_longbridge::PressEvent| {
                        recording.set(!recording.get());
                    }),
            ),
        )
        .animation(ScreenAnimation::Fade)
}

//                         icon(nsh_icon_tabler::Tabler::PlayerPlay)
