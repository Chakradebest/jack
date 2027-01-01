//! Jack's engine. It starts the windows and answers requests from the interface.

mod bar;
mod ears;
mod grounding;
mod guide;
mod learning;
mod memory;
mod models;
mod permissions;
mod platform;
mod screen;
mod secrets;
mod settings;
mod setup;
mod storage;
mod voice;
mod web;

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{
    ipc::Channel,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tokio::sync::{mpsc, watch};

use guide::Nudge;
use models::ai::Ai;
use models::engine::{self, Engine, Model};
use models::Ending;
use permissions::{Action, Broker};
use screen::{Picture, WindowInfo};
use settings::Settings;
use storage::{Activity, Conversation, Message, Store};

const OPEN_KEYS: &str = "ctrl+alt+j";
const STOP_KEYS: &str = "ctrl+alt+backspace";
const DICTATE_KEYS: &str = "Ctrl+Alt+D";

/// Everything the engine keeps while running.
struct Jack {
    store: Store,
    broker: Broker,
    engine: Arc<Engine>,
    setup: setup::Setup,
    busy: AtomicBool,
    /// At most one picture, held only until it is sent or removed.
    picture: Mutex<Option<Picture>>,
    stop: watch::Sender<u64>,
    /// Counts what they asked for, so that a new wish ends the one before.
    wishes: watch::Sender<u64>,
    /// The last window used that isn't Jack: the one the person wants help with.
    last_app: AtomicIsize,
    voice: voice::Voice,
    ears: Arc<ears::Switches>,
    ear_state: Mutex<ears::State>,
    talk_key_down: Mutex<Option<Instant>>,
    bar_closed: Mutex<Option<Instant>>,
    /// The model was loaded early, before anything was asked.
    warm: AtomicBool,
    /// The window to type into, while the dictation key is held and until its words arrive.
    dictate_key: AtomicIsize,
    dictate_into: AtomicIsize,
    /// The icon for each state of the microphone: off, waiting, listening.
    icons: Mutex<Vec<tauri::image::Image<'static>>>,
    /// Set while a lesson runs, to pass on what the person says.
    lesson: Mutex<Option<mpsc::UnboundedSender<Nudge>>>,
    stop_key_ready: AtomicBool,
}

type Reply<T> = Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ChatEvent {
    Started { conversation: i64, waking: bool },
    Text { text: String },
    Finished,
    Stopped,
    Failed { message: String },
}

#[derive(Serialize)]
struct Status {
    /// Why the AI on this computer can't run, if it can't.
    problem: Option<&'static str>,
    installed: Vec<Model>,
    /// The model is on the graphics card right now.
    ready: bool,
    /// The first download is running.
    installing: bool,
    stop_key_ready: bool,
    hears: ears::State,
}

/// Keeps or discards the picture, and tells every window which app Jack sees.
fn hold_picture(app: &AppHandle, picture: Option<Picture>) -> Option<Picture> {
    let _ = app.emit("seeing", picture.as_ref().map(|p| p.app.clone()));
    std::mem::replace(&mut *app.state::<Jack>().picture.lock().unwrap(), picture)
}

#[derive(Serialize)]
struct ApprovalRequest {
    id: u64,
    description: String,
}

fn read_settings(store: &Store) -> Reply<Settings> {
    Settings::read(store)
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Stops everything Jack is doing. Works even while the AI is busy or stuck.
fn stop_all(app: &AppHandle, how: &str) {
    let jack = app.state::<Jack>();
    jack.stop.send_modify(|n| *n += 1);
    jack.broker.cancel_all();
    jack.ears.cancel.store(true, Ordering::SeqCst);
    jack.voice.hush();
    hold_picture(app, None);
    let _ = jack.store.log(&format!("Stopped with {how}"), "You");
    let _ = app.emit("stopped", ());
}

#[tauri::command]
async fn status(jack: State<'_, Jack>) -> Reply<Status> {
    let stop_key_ready = jack.stop_key_ready.load(Ordering::Relaxed);
    let hears = *jack.ear_state.lock().unwrap();
    Ok(Status {
        problem: engine::missing(),
        installed: engine::installed(),
        ready: jack.engine.is_ready(),
        installing: jack.setup.running.load(Ordering::SeqCst),
        stop_key_ready,
        hears,
    })
}

#[tauri::command]
fn settings(jack: State<'_, Jack>) -> Reply<Settings> {
    read_settings(&jack.store)
}

#[tauri::command]
fn change_setting(
    app: AppHandle,
    jack: State<'_, Jack>,
    key: String,
    value: String,
) -> Reply<Settings> {
    settings::check(&key, &value)?;
    jack.store.set_setting(&key, &value).map_err(text)?;
    match key.as_str() {
        "microphone" => jack.ears.on.store(value == "true", Ordering::SeqCst),
        "name" => {
            *jack.ears.name.lock().unwrap() = value.clone();
            if let Some(main) = app.get_webview_window("main") {
                let _ = main.set_title(&value);
            }
        }
        "wake_word" => jack.ears.wake_word.store(value == "true", Ordering::SeqCst),
        _ => jack.voice.hush(), // so a changed voice is never heard halfway
    }
    let _ = app.emit("settings", ());
    show_ears(&app);
    read_settings(&jack.store)
}

#[tauri::command]
fn conversations(jack: State<'_, Jack>) -> Reply<Vec<Conversation>> {
    jack.store.conversations().map_err(text)
}

#[tauri::command]
fn messages(jack: State<'_, Jack>, conversation: i64) -> Reply<Vec<Message>> {
    jack.store.messages(conversation, 1000).map_err(text)
}

#[tauri::command]
fn activity(jack: State<'_, Jack>) -> Reply<Vec<Activity>> {
    jack.store.activity().map_err(text)
}

#[tauri::command]
fn windows_to_look_at(jack: State<'_, Jack>) -> Reply<Vec<WindowInfo>> {
    screen::list(read_settings(&jack.store)?.get("block_list"))
}

/// Picking a window in Jack's list is the permission, for that one picture.
/// The AI cannot call this.
#[tauri::command]
async fn look_at(app: AppHandle, jack: State<'_, Jack>, window: i64) -> Reply<Picture> {
    let block_list = read_settings(&jack.store)?.get("block_list").to_string();
    let stop = jack.stop.subscribe();
    let picture = tauri::async_runtime::spawn_blocking(move || screen::look(window, &block_list))
        .await
        .map_err(text)??;
    jack.store
        .log(&format!("Looked at {}", picture.app), "You")
        .map_err(text)?;
    // If the stop key was pressed meanwhile, throw the picture away.
    if stop.has_changed().unwrap_or(true) {
        return Err("Stopped.".into());
    }
    hold_picture(&app, Some(picture.clone()));
    Ok(picture)
}

#[tauri::command]
fn forget_picture(app: AppHandle) {
    hold_picture(&app, None);
}

/// Marks Jack as busy, and always clears the mark, even after an error.
struct Busy<'a>(&'a AppHandle, &'a AtomicBool);

impl<'a> Busy<'a> {
    fn start(app: &'a AppHandle, flag: &'a AtomicBool) -> Option<Self> {
        if flag.swap(true, Ordering::SeqCst) {
            return None;
        }
        let _ = app.emit("busy", true);
        Some(Self(app, flag))
    }
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.1.store(false, Ordering::SeqCst);
        let _ = self.0.emit("busy", false);
    }
}

#[tauri::command]
async fn send_message(
    app: AppHandle,
    jack: State<'_, Jack>,
    conversation: Option<i64>,
    message: String,
    events: Channel<ChatEvent>,
) -> Reply<()> {
    let message = message.trim();
    if message.is_empty() || message.len() > 20_000 {
        return Err("Please write a message of up to 20,000 characters.".into());
    }
    let _busy = Busy::start(&app, &jack.busy).ok_or("Jack is still answering.")?;
    // Listen for the stop key from the very beginning.
    let stop = jack.stop.subscribe();

    let id = match conversation {
        Some(id) if jack.store.title(id).map_err(text)?.is_some() => id,
        Some(_) => return Err("That conversation no longer exists.".into()),
        None => jack.store.create_conversation(message).map_err(text)?,
    };
    let picture = hold_picture(&app, None);
    let looked_at = picture.as_ref().map(|p| p.app.as_str());
    jack.store
        .add_message(id, "user", message, looked_at)
        .map_err(text)?;
    let options = read_settings(&jack.store)?;
    let ai =
        Ai::new(jack.engine.clone(), &options).map(|ai| ai.knowing(memory::for_the_model(&jack)));
    let online = ai.as_ref().is_ok_and(Ai::is_online);
    let waking = !online && !jack.engine.is_ready();
    events
        .send(ChatEvent::Started {
            conversation: id,
            waking,
        })
        .map_err(text)?;

    let history = jack.store.messages(id, 30).map_err(text)?;
    let mut answer = String::new();
    let ending = match &ai {
        Err(why) => Err(why.clone()),
        Ok(ai) => {
            let ending = ai
                .chat(&history, picture, stop, |piece| {
                    answer.push_str(piece);
                    let _ = events.send(ChatEvent::Text { text: piece.into() });
                })
                .await;
            rest_soon(&app, ai.clone());
            ending
        }
    };
    // Keep whatever was written, even if it was stopped partway.
    if !answer.is_empty() {
        jack.store
            .add_message(id, "assistant", &answer, None)
            .map_err(text)?;
    }
    let last = match ending {
        Ok(Ending::Finished) => ChatEvent::Finished,
        Ok(Ending::Stopped) => ChatEvent::Stopped,
        Err(message) => ChatEvent::Failed { message },
    };
    events.send(last).map_err(text)
}

#[tauri::command]
fn stop_everything(app: AppHandle, how: Option<String>) {
    stop_all(&app, how.as_deref().unwrap_or("a button"));
}

fn ask(jack: &Jack, action: Action) -> ApprovalRequest {
    ApprovalRequest {
        description: action.describe(),
        id: jack.broker.request(action),
    }
}

#[tauri::command]
fn request_delete(jack: State<'_, Jack>, conversation: i64) -> Reply<ApprovalRequest> {
    let title = jack
        .store
        .title(conversation)
        .map_err(text)?
        .ok_or("Already deleted.")?;
    Ok(ask(
        &jack,
        Action::DeleteConversation {
            id: conversation,
            title,
        },
    ))
}

#[tauri::command]
fn request_clear_activity(jack: State<'_, Jack>) -> ApprovalRequest {
    ask(&jack, Action::ClearActivityLog)
}

/// The answer to an approval box. Only here do approved actions really happen.
#[tauri::command]
fn answer_request(jack: State<'_, Jack>, id: u64, allow: bool) -> Reply<()> {
    if !allow {
        jack.broker.take(id);
        return Ok(());
    }
    if jack.busy.load(Ordering::SeqCst) {
        return Err("Wait for the answer to finish, or stop it first.".into());
    }
    match jack.broker.take(id).ok_or("That request has expired.")? {
        Action::DeleteConversation { id, .. } => {
            jack.store.delete_conversation(id).map_err(text)?;
            jack.store
                .log("Deleted a conversation", "You")
                .map_err(text)
        }
        Action::ClearActivityLog => {
            jack.store.clear_activity().map_err(text)?;
            jack.store
                .log("Cleared the activity log", "You")
                .map_err(text)
        }
        Action::Forget { id, .. } => {
            jack.store.forget(Some(id)).map_err(text)?;
            jack.store.log("Forgot something", "You").map_err(text)
        }
        Action::ForgetEverything => {
            jack.store.forget(None).map_err(text)?;
            jack.store.log("Forgot everything", "You").map_err(text)
        }
        Action::DeleteCourse { id, .. } => {
            jack.store.delete_course(&id).map_err(text)?;
            jack.store.log("Deleted a course", "You").map_err(text)
        }
    }
}

#[tauri::command]
fn open_main(app: AppHandle) {
    show_main(&app);
}

/// Passes on what the ears notice. Words go to the bar; sound never leaves `ears`.
fn heard(app: &AppHandle, news: ears::News) {
    let jack = app.state::<Jack>();
    let _ = match news {
        ears::News::State(state) => {
            *jack.ear_state.lock().unwrap() = state;
            if state == ears::State::Listening {
                jack.voice.hush(); // stop talking the moment the person starts
                                   // Only words said while the dictation key was held are typed.
                let into = jack.dictate_key.load(Ordering::SeqCst);
                jack.dictate_into.store(into, Ordering::SeqCst);
                if into == 0 {
                    get_ready(app);
                }
            }
            show_ears(app);
            app.emit("ears", state)
        }
        ears::News::Level(level) => app.emit("ear-level", level),
        ears::News::SoFar(words) => app.emit("hearing", words),
        ears::News::Heard(words) => match jack.dictate_into.swap(0, Ordering::SeqCst) {
            0 => app.emit("heard", words),
            window => match platform::type_into(window, &words) {
                Ok(()) => {
                    let _ = jack.store.log("Typed your dictation", "You");
                    Ok(())
                }
                Err(message) => app.emit(
                    "lesson",
                    guide::Lesson::Problem {
                        message: message.into(),
                    },
                ),
            },
        },
    };
}

/// For tests: someone starts or stops talking, without a microphone.
#[cfg(debug_assertions)]
#[tauri::command]
fn pretend_talking(app: AppHandle, talks: bool) {
    let state = match talks {
        true => ears::State::Listening,
        false => ears::State::Waiting,
    };
    heard(&app, ears::News::State(state));
}

#[tauri::command]
fn ear_state(jack: State<'_, Jack>) -> ears::State {
    *jack.ear_state.lock().unwrap()
}

/// One key, two uses: tap it to type, hold it to talk.
fn talk_key(app: &AppHandle, down: bool) {
    let jack = app.state::<Jack>();
    jack.ears.holding.store(down, Ordering::SeqCst);
    let mut since = jack.talk_key_down.lock().unwrap();
    if down {
        *since = Some(Instant::now());
    } else if since
        .take()
        .is_some_and(|t| t.elapsed() < Duration::from_millis(350))
    {
        summon(app);
    }
}

/// One click on the icon opens the bar, the next closes it.
fn toggle(app: &AppHandle) {
    let open = app
        .get_webview_window("bar")
        .is_some_and(|b| b.is_visible().unwrap_or(false));
    // Pressing the icon already closed an empty bar, because the bar lost focus.
    let just_closed = app
        .state::<Jack>()
        .bar_closed
        .lock()
        .unwrap()
        .is_some_and(|t| t.elapsed() < Duration::from_millis(500));
    if open {
        let _ = app.emit("dismiss", ());
    } else if !just_closed {
        summon(app);
    }
}

fn is_open(app: &AppHandle, window: &str) -> bool {
    app.get_webview_window(window)
        .is_some_and(|w| w.is_visible().unwrap_or(false))
}

fn is_working(jack: &Jack) -> bool {
    let lesson = jack.lesson.lock().unwrap();
    jack.busy.load(Ordering::SeqCst) || lesson.as_ref().is_some_and(|l| !l.is_closed())
}

/// Leaves the graphics card a minute after the last answer, so the next question doesn't have
/// to load the model again. Leaves at once when a game or a video fills the screen.
fn rest_soon(app: &AppHandle, ai: Ai) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        for _ in 0..60 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if is_working(&app.state::<Jack>()) {
                return; // the new question will tidy up after itself
            }
            if platform::screen_is_taken() {
                break;
            }
        }
        ai.rest().await;
        let _ = app.emit("settings", ()); // so the window says "Asleep" again
    });
}

/// Loads the model while the person is still talking or typing.
fn get_ready(app: &AppHandle) {
    let jack = app.state::<Jack>();
    let ai = read_settings(&jack.store).and_then(|o| Ai::new(jack.engine.clone(), &o));
    if let Ok(ai) = ai {
        jack.warm.store(true, Ordering::SeqCst);
        tauri::async_runtime::spawn(async move { ai.warm_up().await });
    }
}

/// They have said everything, so Jack needn't wait for a pause.
#[tauri::command]
fn finish_talking(jack: State<'_, Jack>) {
    jack.ears.done.store(true, Ordering::SeqCst);
}

/// Hold to dictate: the words are typed into the app in front.
fn dictate_key(app: &AppHandle, down: bool) {
    let jack = app.state::<Jack>();
    let window = if down { platform::window_in_front() } else { 0 };
    jack.dictate_key.store(window, Ordering::SeqCst);
    jack.ears.holding.store(down, Ordering::SeqCst);
}

/// Brings up the bar, ready to type, for the app the person is using.
fn summon(app: &AppHandle) {
    get_ready(app);
    let _ = bar::open(app, 380.0, 42.0);
    if let Some(bar) = app.get_webview_window("bar") {
        let _ = bar.set_focus();
    }
    platform::insist_on_focus("Jack bar");
    let _ = app.emit("summon", ());
}

/// The app Jack would teach right now, or `None` if it can't or mustn't look at it.
#[tauri::command]
fn current_app(jack: State<'_, Jack>) -> Reply<Option<WindowInfo>> {
    let block_list = read_settings(&jack.store)?.get("block_list").to_string();
    let last = screen::info(jack.last_app.load(Ordering::Relaxed), &block_list);
    // Right after Jack has started, nobody has switched apps yet. Then it is the front one.
    Ok(last.or_else(|| screen::list(&block_list).ok()?.into_iter().next()))
}

/// Asking is the permission to look at the app in front, until Jack has answered or the
/// lesson ends. Without an app that Jack may look at, it can still answer questions.
#[tauri::command]
fn ask_jack(app: AppHandle, jack: State<'_, Jack>, window: Option<i64>, goal: String) -> Reply<()> {
    begin(app, &jack, window, goal, None)
}

/// Where the person can put guides to more apps.
fn own_guides(app: &AppHandle) -> Option<std::path::PathBuf> {
    match std::env::var_os("JACK_TEST_DATA") {
        Some(test) => Some(std::path::PathBuf::from(test).join("guides")),
        None => Some(app.path().app_local_data_dir().ok()?.join("guides")),
    }
}

/// Shows that folder, with a page that explains how to write one.
#[tauri::command]
fn open_guides(app: AppHandle) -> Reply<()> {
    let folder = own_guides(&app).ok_or("There is no folder for guides.")?;
    std::fs::create_dir_all(&folder).map_err(text)?;
    let example = folder.join("How to add an app.md");
    if !example.exists() {
        std::fs::write(&example, include_str!("../guides/how-to-add-an-app.md")).map_err(text)?;
    }
    let program = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(&folder)
        .spawn()
        .map_err(text)?;
    Ok(())
}

/// About ten pages of text, or an hour of talking.
const LONGEST_WISH: usize = 24_000;

/// Answers or teaches. `lesson` is the course and lesson to tick off once the goal is reached.
fn begin(
    app: AppHandle,
    jack: &Jack,
    window: Option<i64>,
    goal: String,
    lesson: Option<(String, String)>,
) -> Reply<()> {
    let goal = goal.trim().to_string();
    if goal.is_empty() || goal.len() > LONGEST_WISH {
        return Err(
            "That is more than I can take in at once. Tell me the first part, then the rest."
                .into(),
        );
    }
    let options = read_settings(&jack.store)?;
    let info = match window {
        Some(w) => Some(
            screen::info(w as isize, options.get("block_list"))
                .ok_or("That window is closed, minimised or on your “never look at” list.")?,
        ),
        None => None,
    };
    if let Some(folder) = own_guides(&app) {
        guide::read_own(&folder);
    }
    let name = info.as_ref().map(|i| i.app.clone()).unwrap_or_default();
    let title = info.as_ref().map(|i| i.title.as_str()).unwrap_or_default();
    let site = window
        .filter(|_| guide::is_browser(&name))
        .and_then(|w| platform::website(w as isize));
    let (place, known) = guide::place(&name, title, site.as_deref());
    let web = options.on("web");
    let what = if name.is_empty() {
        "Answered a question".into()
    } else {
        format!("Looked at {name} to help")
    };
    let how = if web { ", may search the web" } else { "" };
    jack.store
        .log(&format!("{what}{how}"), "You")
        .map_err(text)?;
    let (send, nudges) = mpsc::unbounded_channel();
    // A new wish ends a lesson that was still running.
    jack.wishes.send_modify(|n| *n += 1);
    *jack.lesson.lock().unwrap() = Some(send);
    let setup = guide::Setup {
        ai: Ai::new(jack.engine.clone(), &options)?,
        length: options.get("text_length").into(),
        goal,
        story: String::new(),
        thing: String::new(),
        window: info.as_ref().map(|i| i.id as isize),
        guide: known,
        name: place,
        web,
        google_key: secrets::google(&options),
        manner: options.manner(),
        called: options.get("name").into(),
        suggest: options.on("suggest"),
        notes: String::new(),
        looking: None,
        closest: String::new(),
        about: memory::for_the_model(jack),
        route: guide::Route::default(),
        part: None,
        see: String::new(),
        whole: String::new(),
        stop: jack.stop.subscribe(),
        newer: jack.wishes.subscribe(),
        nudges,
        app: app.clone(),
    };
    let _ = app.emit("seeing", info.map(|i| i.app));
    tauri::async_runtime::spawn(async move {
        let ai = setup.ai.clone();
        let Some(reached) = guide::teach(setup).await else {
            return;
        };
        if let Some((course, lesson)) = lesson.filter(|_| reached) {
            let _ = app
                .state::<Jack>()
                .store
                .set_learned(&course, &lesson, true);
            let _ = app.emit("learned", ());
        }
        let _ = app.emit("seeing", None::<String>);
        rest_soon(&app, ai);
        tokio::time::sleep(Duration::from_millis(400)).await;
        if let Some(overlay) = app.get_webview_window("overlay") {
            let _ = overlay.hide();
        }
    });
    Ok(())
}

/// Downloads the AI and voice for "full" or "light". Starting again carries on.
#[tauri::command]
async fn set_up(app: AppHandle, jack: State<'_, Jack>, edition: String) -> Reply<()> {
    let model = setup::model_of(&edition).ok_or("Unknown version.")?;
    let to = engine::DOWNLOADS.get().ok_or("Jack is still starting.")?;
    if jack.setup.running.swap(true, Ordering::SeqCst) {
        return Err("The download is already running.".into());
    }
    jack.setup.cancel.store(false, Ordering::SeqCst);
    let _ = jack
        .store
        .log(&format!("Started downloading the {edition} version"), "You");
    let result = setup::run(&app, &jack.setup, to, &edition).await;
    jack.setup.running.store(false, Ordering::SeqCst);
    if result.is_ok() {
        jack.store.set_setting("model", model).map_err(text)?;
    }
    let _ = app.emit("settings", ());
    result
}

#[tauri::command]
fn stop_set_up(jack: State<'_, Jack>) {
    jack.setup.cancel.store(true, Ordering::SeqCst);
}

/// Saves or removes a key. It goes straight to Windows' Credential Manager.
#[tauri::command]
fn save_key(app: AppHandle, name: String, key: String) -> Reply<()> {
    if !secrets::NAMES.contains(&name.as_str()) || key.len() > 1000 {
        return Err("That key can't be saved.".into());
    }
    secrets::write(&name, key.trim())?;
    app.emit("settings", ()).map_err(text)
}

/// Says only whether a key is saved, never what it is.
#[tauri::command]
fn has_key(name: String) -> bool {
    secrets::read(&name).is_some()
}

/// Can Jack speak like the recording the person added?
#[tauri::command]
fn own_voice() -> bool {
    voice::has_own()
}

#[tauri::command]
fn try_voice(jack: State<'_, Jack>) -> Reply<()> {
    use voice::feeling::Feeling::*;
    let options = read_settings(&jack.store)?;
    let parts = [
        (
            format!(
                "Hi, I'm {}. What would you like to learn today?",
                options.get("name")
            ),
            Curious,
        ),
        (
            "Click Effects. That's where your titles live.".into(),
            Gentle,
        ),
        ("You did it! That looks great.".into(), Excited),
    ];
    jack.voice.say(parts.into(), voice::Choice::from(&options));
    Ok(())
}

#[tauri::command]
fn tell_lesson(jack: State<'_, Jack>, nudge: Nudge) {
    if let Some(lesson) = &*jack.lesson.lock().unwrap() {
        let _ = lesson.send(nudge);
    }
}

/// Covers the screen that shows this point with the see-through drawing window.
/// Returns that screen's top left corner.
pub(crate) fn place_overlay(app: &AppHandle, point: (i32, i32)) -> tauri::Result<()> {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return Ok(());
    };
    let Some(screen) = overlay.monitor_from_point(point.0 as f64, point.1 as f64)? else {
        return Ok(());
    };
    let (at, size) = (*screen.position(), *screen.size());
    if overlay.outer_position()? != at || !overlay.is_visible()? {
        overlay.set_position(at)?;
        // One pixel short, so Windows doesn't treat it as a fullscreen game.
        overlay.set_size(tauri::PhysicalSize::new(size.width, size.height - 1))?;
        // Linux can only let clicks through a window that is already there.
        if cfg!(target_os = "linux") {
            overlay.show()?;
        }
        overlay.set_ignore_cursor_events(true)?;
        platform::let_clicks_through("Jack cursor");
        overlay.show()?;
    }
    app.emit("overlay-origin", (at.x, at.y))
}

/// Opens the bar at this size, or closes it when the size is zero.
#[tauri::command]
fn shape_bar(app: AppHandle, width: f64, height: f64) -> Reply<()> {
    if width > 0.0 {
        return bar::open(&app, width, height).map_err(text);
    }
    if app
        .get_webview_window("bar")
        .is_some_and(|b| b.is_visible().unwrap_or(false))
    {
        *app.state::<Jack>().bar_closed.lock().unwrap() = Some(Instant::now());
    }
    bar::close(&app).map_err(text)?;
    // Opened but never asked: give the graphics card back.
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let jack = app.state::<Jack>();
        let in_use = is_working(&jack) || is_open(&app, "bar");
        if !in_use && jack.warm.swap(false, Ordering::SeqCst) {
            if let Ok(ai) =
                read_settings(&jack.store).and_then(|o| Ai::new(jack.engine.clone(), &o))
            {
                ai.rest().await;
            }
        }
    });
    Ok(())
}

/// The icon by the clock always tells the truth about the microphone.
fn show_ears(app: &AppHandle) {
    let jack = app.state::<Jack>();
    let (icon, words) = match *jack.ear_state.lock().unwrap() {
        ears::State::Off => (0, "microphone off"),
        ears::State::Unavailable => (0, "no microphone found"),
        ears::State::Waiting => (1, "waiting for its name"),
        ears::State::Listening | ears::State::Understanding => (2, "listening"),
    };
    let drawn = jack.icons.lock().unwrap().get(icon).cloned();
    let icon = drawn.unwrap_or_else(|| match icon {
        0 => tauri::include_image!("icons/tray-off.png"),
        1 => tauri::include_image!("icons/tray-on.png"),
        _ => tauri::include_image!("icons/tray-listening.png"),
    });
    if let Some(tray) = app.tray_by_id("jack") {
        let _ = tray.set_icon(Some(icon));
        let name = jack.ears.name.lock().unwrap().clone();
        let _ = tray.set_tooltip(Some(format!("{name}: {words}")));
    }
}

/// Puts on the icons drawn from the chosen character and colour: off, waiting, listening.
#[tauri::command]
fn wear_icons(
    app: AppHandle,
    jack: State<'_, Jack>,
    size: u32,
    icons: Vec<Vec<u8>>,
    png: String,
) -> Reply<()> {
    let right = size <= 256 && icons.len() == 3;
    if !right || icons.iter().any(|i| i.len() != (size * size * 4) as usize) {
        return Err("Those icons have the wrong size.".into());
    }
    let icons: Vec<_> = icons
        .into_iter()
        .map(|i| tauri::image::Image::new_owned(i, size, size))
        .collect();
    if let Some(main) = app.get_webview_window("main") {
        main.set_icon(icons[1].clone()).map_err(text)?;
        use base64::Engine as _;
        let png = base64::engine::general_purpose::STANDARD
            .decode(png)
            .map_err(text)?;
        // A test must never touch the person's own shortcuts.
        let testing = std::env::var_os("JACK_TEST_DATA").is_some();
        let folder = if testing {
            None
        } else {
            app.path().app_local_data_dir().ok()
        };
        platform::wear_icon(&main, png, folder);
    }
    *jack.icons.lock().unwrap() = icons;
    show_ears(&app);
    Ok(())
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Jack", true, None::<&str>)?;
    let window = MenuItem::with_id(
        app,
        "window",
        "Conversations and settings",
        true,
        None::<&str>,
    )?;
    let stop = MenuItem::with_id(app, "stop", "Stop everything", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Jack", true, None::<&str>)?;
    let tray = TrayIconBuilder::with_id("jack")
        .tooltip("Jack")
        .menu(&Menu::with_items(app, &[&open, &window, &stop, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => summon(app),
            "window" => show_main(app),
            "stop" => stop_all(app, "the tray menu"),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                toggle(tray.app_handle());
            }
        });
    tray.build(app)?;
    show_ears(app);
    Ok(())
}

pub fn run() {
    // Newer Linux desktops don't let a program choose where its windows go, which a pointer
    // needs. Through X11, which they still offer, it can.
    #[cfg(target_os = "linux")]
    if std::env::var_os("DISPLAY").is_some() && std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11");
    }
    let mut builder = tauri::Builder::default();
    // Starting Jack twice just brings the first one forward. A test runs beside it instead, so
    // nobody's own Jack has to be closed.
    if !(cfg!(debug_assertions) && std::env::var_os("JACK_TEST_DATA").is_some()) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_main(app)
        }));
    }
    builder
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, keys, event| {
                    let down = event.state() == ShortcutState::Pressed;
                    if Ok(*keys) == DICTATE_KEYS.parse::<Shortcut>().map_err(|_| ()) {
                        dictate_key(app, down);
                    } else if Ok(*keys) != STOP_KEYS.parse::<Shortcut>().map_err(|_| ()) {
                        talk_key(app, down);
                    } else if down {
                        stop_all(app, "the stop key");
                    }
                })
                .build(),
        )
        .setup(|app| {
            // Test runs use their own folder, so they never touch real chats.
            let folder = match std::env::var_os("JACK_TEST_DATA") {
                Some(test) if cfg!(debug_assertions) => test.into(),
                _ => app.path().app_local_data_dir()?,
            };
            std::fs::create_dir_all(&folder)?;
            let _ = engine::DOWNLOADS.set(folder.join("models"));
            if let Ok(packed) = app.path().resource_dir() {
                let _ = engine::PACKED.set(packed);
            }
            let store = Store::open(&folder.join("jack.db"))?;
            let options = read_settings(&store)?;
            let hearing = Arc::new(ears::Switches::default());
            // A test must never open the real microphone.
            let testing = cfg!(debug_assertions) && std::env::var_os("JACK_TEST_DATA").is_some();
            let microphone = options.on("microphone") && !testing;
            hearing.on.store(microphone, Ordering::SeqCst);
            *hearing.name.lock().unwrap() = options.get("name").into();
            hearing
                .wake_word
                .store(options.on("wake_word"), Ordering::SeqCst);
            app.manage(Jack {
                store,
                broker: Broker::default(),
                engine: Arc::default(),
                setup: setup::Setup::default(),
                busy: AtomicBool::new(false),
                picture: Mutex::new(None),
                stop: watch::channel(0).0,
                wishes: watch::channel(0).0,
                last_app: AtomicIsize::new(0),
                voice: voice::Voice::new(hearing.jack_talks.clone()),
                ears: hearing.clone(),
                ear_state: Mutex::new(ears::State::Off),
                talk_key_down: Mutex::default(),
                dictate_key: AtomicIsize::new(0),
                warm: AtomicBool::new(false),
                bar_closed: Mutex::default(),
                dictate_into: AtomicIsize::new(0),
                icons: Mutex::default(),
                lesson: Mutex::new(None),
                stop_key_ready: AtomicBool::new(false),
            });
            // Another program may already own these keys, so don't assume success.
            let _ = app.global_shortcut().register(OPEN_KEYS);
            let _ = app.global_shortcut().register(DICTATE_KEYS);
            let ready = app.global_shortcut().register(STOP_KEYS).is_ok();
            app.state::<Jack>()
                .stop_key_ready
                .store(ready, Ordering::Relaxed);
            // Only now is the engine ready to answer, so only now may the windows open.
            #[allow(unused_mut)]
            for mut window in app.config().app.windows.clone() {
                // On Linux a window that people can't resize can't be resized by Jack either.
                #[cfg(target_os = "linux")]
                {
                    window.resizable = true;
                }
                tauri::WebviewWindowBuilder::from_config(app.handle(), &window)?.build()?;
            }
            build_tray(app.handle())?;
            // Opened from the Start menu, so show something. Tests stay out of the way.
            if !testing {
                show_main(app.handle());
            }
            let handle = app.handle().clone();
            ears::start(hearing, move |news| heard(&handle, news));
            // Remember which app the person was in, so Jack knows what to help with.
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                if let Some(window) = screen::in_front() {
                    handle
                        .state::<Jack>()
                        .last_app
                        .store(window, Ordering::Relaxed);
                }
                std::thread::sleep(Duration::from_millis(250));
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps Jack in the tray. Quit from the tray menu.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            status,
            settings,
            change_setting,
            conversations,
            messages,
            activity,
            send_message,
            stop_everything,
            request_delete,
            request_clear_activity,
            answer_request,
            open_main,
            current_app,
            ear_state,
            ask_jack,
            wear_icons,
            set_up,
            stop_set_up,
            tell_lesson,
            save_key,
            has_key,
            try_voice,
            own_voice,
            #[cfg(debug_assertions)]
            pretend_talking,
            shape_bar,
            finish_talking,
            windows_to_look_at,
            look_at,
            forget_picture,
            open_guides,
            memory::memories,
            memory::add_memory,
            memory::change_memory,
            memory::request_forget,
            learning::courses,
            learning::set_learned,
            learning::start_lesson,
            learning::make_course,
            learning::request_delete_course
        ])
        .run(tauri::generate_context!())
        .expect("Jack could not start");
}
