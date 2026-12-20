use nsh_base::nav_page;
use nsh_base::{SelectItem, theme};
use nsh_core::mobile::{TabBarItem, TabIcon, tab_bar};
use nsh_core::prelude::*;
use nsh_icon_tabler::icon;
use nsh_longbridge::{Size, ToastKind};

use crate::Route;
use crate::languages::LANGUAGES;
use crate::utils::recording::record;

pub fn dashboard() -> NavPage {
    let recording = signal(false);
    let language = signal(None::<SharedString>);
    let transcript_words = signal(Vec::<String>::new());

    nav_page()
        .title("Dashboard")
        .p_4()
        .bg(theme().background)
        .flex_col()
        .gap_8()
        .child(view().child(nsh_longbridge::toaster()).flex_col().gap_8())
        .child(
            view()
                .items_center()
                .mt_4()
                .child(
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
                            haptic(Haptic::Impact(HapticImpact::Heavy));
                            if recording.get() {
                                recording.set(!recording.get());
                                return;
                            }
                            transcript_words.set(Vec::new());

                            spawn(async move {
                                match record(recording, language, transcript_words).await {
                                    Ok(()) => {
                                        eprintln!("Recording finished successfully");
                                    }
                                    Err(err) => {
                                        eprintln!("Recording error: {err:?}");
                                        recording.set(false);
                                        nsh_longbridge::toast(format!(
                                            "Failed to start recording: {err}"
                                        ))
                                        .kind(ToastKind::Error)
                                        .show();
                                    }
                                }
                            });
                        }),
                )
                .child(
                    nsh_longbridge::select()
                        .searchable(true)
                        .placeholder("Select a language")
                        .size(Size::Lg)
                        .mt_8()
                        .value(move || language.get())
                        .on_change(move |value: &Option<SharedString>| language.set(value.clone()))
                        .items(
                            LANGUAGES
                                .iter()
                                .map(|lang| SelectItem::new(lang.transcribe_code, lang.name))
                                .collect::<Vec<_>>(),
                        )
                        .opacity(move || if recording.get() { 0.0 } else { 1.0 })
                        .scale(move || if recording.get() { 0.5 } else { 1.0 })
                        .transition_all()
                        .ease_in_out()
                        .duration(200.0),
                )
                .child(
                    view()
                        .opacity(move || if recording.get() { 1.0 } else { 0.0 })
                        .flex_row()
                        .flex_wrap()
                        .gap_1()
                        .child(each(
                            move || {
                                transcript_words
                                    .get()
                                    .into_iter()
                                    .enumerate()
                                    .collect::<Vec<_>>()
                            },
                            |entry: &(usize, String)| entry.0,
                            |word, _index| {
                                let enter = motion().entering(MotionPreset::FadeInUp);

                                view().bind_motion(&enter).child(
                                    text(move || word.get().1)
                                        .text_color(rgb(0xffffff))
                                        .text_xl(),
                                )
                            },
                        )),
                ),
        )
        .animation(ScreenAnimation::Fade)
}

pub fn app_bar(routes: Signal<Vec<Route>>, selected_tab: Signal<u32>) -> impl IntoElement {
    tab_bar()
        .items(vec![
            TabBarItem::new("Recording").icon(TabIcon::svg(include_str!(
                "../../assets/icons/recording.svg"
            ))),
            TabBarItem::new("Metrics")
                .icon(TabIcon::svg(include_str!("../../assets/icons/metrics.svg"))),
            TabBarItem::new("Settings").icon(TabIcon::svg(include_str!(
                "../../assets/icons/settings.svg"
            ))),
        ])
        .selected_index(selected_tab)
        .on_change(move |index: &u32| {
            selected_tab.set(*index);

            let route = match *index {
                0 => Route::Dashboard,
                1 => Route::Metrics,
                2 => Route::Settings,
                _ => Route::Dashboard,
            };

            // On change la page racine au lieu de push une nouvelle page.
            routes.set(vec![route]);
        })
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
}
