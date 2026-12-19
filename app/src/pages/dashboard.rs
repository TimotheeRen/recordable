use std::sync::Arc;

use aws_config::{BehaviorVersion, Region};
use aws_sdk_transcribestreaming::Client;
use nsh_base::{SelectItem, theme};
use nsh_base::{Theme, nav_page};
use nsh_core::prelude::*;
use nsh_icon_tabler::icon;
use nsh_longbridge::Size;
use nsh_microphone::{
    AudioChunk, ChunkSink, Encoder, NativeRecorder, Output, RecordConfig, Recorder,
};

use crate::languages::LANGUAGES;
use crate::{JAKARTA, Route};

pub fn dashboard(routes: Signal<Vec<Route>>) -> NavPage {
    let recording = signal(false);
    let language = signal(None::<SharedString>);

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
                            spawn(async move { record(recording, language).await });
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
                        ),
                ),
        )
        .animation(ScreenAnimation::Fade)
}

async fn record(recording: Signal<bool>, language: Signal<Option<SharedString>>) {
    recording.set(!recording.get());
    let mut config = RecordConfig::default();
    config.sample_rate = 16_000;
    config.channels = 1;
    config.encoder = Encoder::Pcm16bits;
    config.output = Output::Stream;
    let sink: ChunkSink = Arc::new(move |chunk: AudioChunk| println!("Audio chunk: {:?}", chunk));
    Recorder::new().start(&config, sink);

    let config = aws_config::defaults(BehaviorVersion::latest())
        .no_credentials()
        .region(Region::new("eu-west-3"))
        // .http_client(http_client)
        .load()
        .await;

    let Some(selected_code) = language.get() else {
        nsh_longbridge::toast("No language selected.");
        return;
    };

    let Some(selected_language) = LANGUAGES
        .iter()
        .find(|lang| lang.transcribe_code == selected_code.as_str())
    else {
        nsh_longbridge::toast("Unsupported language.");
        return;
    };

    let _client = Client::new(&config)
        .start_stream_transcription()
        .language_code(selected_language.transcribe_id.clone());
}
