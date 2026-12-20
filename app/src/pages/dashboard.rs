use futures_lite::StreamExt;
use nsh_secure_storage::{CallOptions, SecureStorage, SecureStorageOptions};
use std::sync::Arc;

use aws_config::{BehaviorVersion, Region};
use aws_credential_types::Credentials;
use aws_sdk_transcribestreaming::Client;
use aws_sdk_transcribestreaming::primitives::Blob;
use aws_sdk_transcribestreaming::types::{
    AudioEvent, AudioStream, MediaEncoding, TranscriptResultStream,
};
use nsh_base::{SelectItem, theme};
use nsh_base::{Theme, nav_page};
use nsh_core::prelude::*;
use nsh_icon_tabler::icon;
use nsh_longbridge::Size;
use nsh_microphone::{
    AudioChunk, ChunkSink, Encoder, NativeRecorder, Output, RecordConfig, Recorder,
};
use std::time::SystemTime;

use crate::languages::LANGUAGES;
use crate::{JAKARTA, Route};

pub fn dashboard(routes: Signal<Vec<Route>>) -> NavPage {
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
                                        nsh_longbridge::toast("Failed to start recording.");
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
                        ),
                ),
        )
        .animation(ScreenAnimation::Fade)
}

async fn record(
    recording: Signal<bool>,
    language: Signal<Option<SharedString>>,
    transcript_words: Signal<Vec<String>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    recording.set(!recording.get());

    let mut config = RecordConfig::default();
    config.sample_rate = 16_000;
    config.channels = 1;
    config.encoder = Encoder::Pcm16bits;
    config.output = Output::Stream;

    let (tx, rx) = async_channel::bounded(32);

    let sink: ChunkSink = Arc::new(move |chunk| {
        let _ = tx.try_send(to_audio_event(chunk));
    });

    let Some(selected_code) = language.get() else {
        return Err(std::io::Error::other("No language selected").into());
    };

    let Some(selected_language) = LANGUAGES
        .iter()
        .find(|lang| lang.transcribe_code == selected_code.as_str())
    else {
        return Err(std::io::Error::other("Unsupported language").into());
    };

    let recorder = Recorder::new();
    recorder.start(&config, sink).await?;

    let storage = SecureStorage::new(SecureStorageOptions::default());

    let identity_token = storage
        .read("identity_token", &CallOptions::default())
        .await
        .map_err(|err| std::io::Error::other(format!("Failed to read identity token: {err:?}")))?
        .ok_or_else(|| std::io::Error::other("Missing identity token"))?;

    let config = aws_config::defaults(BehaviorVersion::latest())
        .credentials_provider(get_transcribe_credentials(identity_token.as_str()).await?)
        .region(Region::new(TRANSCRIBE_REGION))
        .load()
        .await;

    let mut output = Client::new(&config)
        .start_stream_transcription()
        .language_code(selected_language.transcribe_id.clone())
        .media_sample_rate_hertz(16_000)
        .media_encoding(MediaEncoding::Pcm)
        .audio_stream(rx.map(Ok).into())
        .send()
        .await?;

    eprintln!("Transcribe stream started");

    while let Some(event) = output.transcript_result_stream.recv().await? {
        match event {
            TranscriptResultStream::TranscriptEvent(event) => {
                if let Some(transcript) = event.transcript() {
                    for result in transcript.results() {
                        let Some(alternative) = result.alternatives().first() else {
                            continue;
                        };

                        let text = alternative.transcript().unwrap_or_default();

                        if result.is_partial() {
                            eprintln!("Partial: {text}");
                        } else {
                            eprintln!("Final: {text}");

                            let new_words: Vec<String> =
                                text.split_whitespace().map(String::from).collect();

                            transcript_words.update(|words| {
                                words.extend(new_words);
                            });

                            eprintln!("Words: {:?}", transcript_words.get());
                        }
                    }
                }
            }

            other => {
                eprintln!("Unexpected Transcribe event: {other:?}");
            }
        }
    }

    recording.set(false);
    Ok(())
}

fn to_audio_event(chunk: AudioChunk) -> AudioStream {
    AudioStream::AudioEvent(
        AudioEvent::builder()
            .audio_chunk(Blob::new(
                chunk
                    .data
                    .iter()
                    .flat_map(|s| s.to_le_bytes())
                    .collect::<Vec<_>>(),
            ))
            .build(),
    )
}

const IDENTITY_REGION: &str = "eu-west-3";
const TRANSCRIBE_REGION: &str = "eu-west-1";

const IDENTITY_POOL_ID: &str = "eu-west-3:d98a127e-06ac-4047-8365-79a6e1f113fe";

const USER_POOL_PROVIDER: &str = "cognito-idp.eu-west-3.amazonaws.com/eu-west-3_XzYnreaxT";

async fn get_transcribe_credentials(
    id_token: &str,
) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
    let cognito_config = aws_config::defaults(BehaviorVersion::latest())
        .region(Region::new(IDENTITY_REGION))
        .no_credentials()
        .load()
        .await;

    let cognito = aws_sdk_cognitoidentity::Client::new(&cognito_config);

    let identity = cognito
        .get_id()
        .identity_pool_id(IDENTITY_POOL_ID)
        .logins(USER_POOL_PROVIDER, id_token)
        .send()
        .await?;

    let identity_id = identity
        .identity_id()
        .ok_or_else(|| std::io::Error::other("Missing Cognito Identity ID"))?;

    let output = cognito
        .get_credentials_for_identity()
        .identity_id(identity_id)
        .logins(USER_POOL_PROVIDER, id_token)
        .send()
        .await?;

    let credentials = output
        .credentials()
        .ok_or_else(|| std::io::Error::other("Missing AWS credentials"))?;

    let access_key = credentials
        .access_key_id()
        .ok_or_else(|| std::io::Error::other("Missing access key"))?;

    let secret_key = credentials
        .secret_key()
        .ok_or_else(|| std::io::Error::other("Missing secret key"))?;

    let session_token = credentials.session_token().map(str::to_owned);

    let expiration = credentials
        .expiration()
        .and_then(|date| SystemTime::try_from(date.clone()).ok());

    Ok(Credentials::new(
        access_key,
        secret_key,
        session_token,
        expiration,
        "cognito-identity-pool",
    ))
}
