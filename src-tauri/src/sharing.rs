//! Selah's pages for other devices.
//!
//! A small web server that hands out the same interface the windows use: a view
//! for the stage, words for OBS or vMix, a copy of the screen and a remote
//! control. It is off until the operator turns it on, everything it tells needs
//! the code shown in Settings, and only the few commands in [`run_command`] can
//! be given through it.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::net::{IpAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};
use tiny_http::{Header, Method, Request, Response, Server};

use crate::commands::presentation as live;
use crate::errors::AppError;
use crate::models::presentation::{PresentationItem, ScreenMode};
use crate::models::settings::{Reach, SharingSettings};
use crate::remote::LiveAction;
use crate::state::AppState;

/// First port tried; the next few follow in case another program has it.
const PORT: u16 = 7070;
/// How long a page waits for news before asking again.
const WAIT: Duration = Duration::from_secs(20);
/// How many seconds words stay up as captions.
const CAPTIONS_FOR: i64 = 20;
/// Wrong codes one device may send before it has to wait.
const TRIES: u32 = 10;
const LOCKOUT: Duration = Duration::from_secs(60);
/// Requests answered at the same time. Each open page holds one.
const MAX_REQUESTS: usize = 128;
/// Most of a file sent in one answer; players ask for the rest.
const MAX_PART: u64 = 4 * 1024 * 1024;

/// Whether the pages can be opened, for Settings.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharingState {
    /// Address for this computer, such as `http://localhost:7070`.
    pub local: Option<String>,
    /// Address for other devices, when they are let in and there is a network.
    pub network: Option<String>,
    pub code: String,
    /// Why the pages could not be turned on.
    pub problem: Option<String>,
}

struct Running {
    server: Arc<Server>,
    thread: JoinHandle<()>,
    settings: SharingSettings,
    port: u16,
}

#[derive(Default)]
struct Shared {
    /// Goes up whenever something a page shows has changed.
    version: Mutex<u64>,
    news: Condvar,
    /// Files the pages may read: only what has been shown to them.
    files: Mutex<HashSet<PathBuf>>,
    wrong: Mutex<HashMap<IpAddr, (u32, Instant)>>,
    busy: AtomicUsize,
}

pub struct Sharing {
    app: AppHandle,
    running: Mutex<Option<Running>>,
    problem: Mutex<Option<String>>,
    shared: Arc<Shared>,
}

/// None of these locks guard anything a panic could leave half done.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Sharing {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            running: Mutex::new(None),
            problem: Mutex::new(None),
            shared: Arc::default(),
        }
    }

    /// Tells every open page to look again.
    pub fn changed(&self) {
        *lock(&self.shared.version) += 1;
        self.shared.news.notify_all();
    }

    /// Turns the pages on or off to match the settings.
    pub fn apply(&self, settings: &SharingSettings) {
        let mut running = lock(&self.running);
        if running.as_ref().is_some_and(|r| r.settings == *settings) {
            return;
        }
        if let Some(old) = running.take() {
            let port = old.port;
            old.server.unblock();
            let _ = old.thread.join();
            drop(old.server);
            wait_until_free(port);
        }
        *lock(&self.problem) = None;
        if settings.reach == Reach::Off {
            return;
        }
        match self.start(settings) {
            Ok(started) => {
                tracing::info!(port = started.port, "pages for other devices are on");
                *running = Some(started);
            }
            Err(err) => {
                tracing::warn!(error = %err, "pages for other devices could not be turned on");
                *lock(&self.problem) = Some(err);
            }
        }
    }

    fn start(&self, settings: &SharingSettings) -> Result<Running, String> {
        let host = match settings.reach {
            Reach::Network => "0.0.0.0",
            _ => "127.0.0.1",
        };
        let mut failure = String::new();
        for port in PORT..PORT + 10 {
            match Server::http((host, port)) {
                Ok(server) => {
                    let server = Arc::new(server);
                    let thread = std::thread::spawn({
                        let (server, app) = (server.clone(), self.app.clone());
                        let (shared, code) = (self.shared.clone(), settings.code.clone());
                        move || {
                            for request in server.incoming_requests() {
                                answer_in_thread(&app, &shared, &code, request);
                            }
                        }
                    });
                    return Ok(Running {
                        server,
                        thread,
                        settings: settings.clone(),
                        port,
                    });
                }
                Err(err) => failure = err.to_string(),
            }
        }
        Err(failure)
    }

    pub fn state(&self) -> SharingState {
        let running = lock(&self.running);
        let problem = lock(&self.problem).clone();
        let Some(running) = running.as_ref() else {
            return SharingState {
                problem,
                ..Default::default()
            };
        };
        let port = running.port;
        SharingState {
            local: Some(format!("http://localhost:{port}")),
            network: (running.settings.reach == Reach::Network)
                .then(network_address)
                .flatten()
                .map(|address| format!("http://{address}:{port}")),
            code: running.settings.code.clone(),
            problem,
        }
    }
}

/// The old server lets go of its port a moment after it was stopped. Without
/// waiting, the next one would move to another port, and every address already
/// given to OBS or a phone would be wrong.
fn wait_until_free(port: u16) {
    for _ in 0..80 {
        if std::net::TcpListener::bind(("0.0.0.0", port)).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// This computer's address on the local network.
///
/// Connecting a UDP socket sends nothing; it only makes the system choose which
/// of its addresses it would use. The later ones work without internet.
fn network_address() -> Option<IpAddr> {
    [
        "8.8.8.8",
        "192.168.255.254",
        "10.255.255.254",
        "172.31.255.254",
    ]
    .iter()
    .find_map(|target| {
        let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect((*target, 80)).ok()?;
        let address = socket.local_addr().ok()?.ip();
        (!address.is_loopback() && !address.is_unspecified()).then_some(address)
    })
}

fn answer_in_thread(app: &AppHandle, shared: &Arc<Shared>, code: &str, request: Request) {
    if shared.busy.fetch_add(1, Ordering::SeqCst) >= MAX_REQUESTS {
        shared.busy.fetch_sub(1, Ordering::SeqCst);
        let _ = request.respond(Response::empty(503));
        return;
    }
    let (app, shared, code) = (app.clone(), shared.clone(), code.to_string());
    std::thread::spawn(move || {
        let mut request = request;
        let reply = answer(&app, &shared, &code, &mut request);
        // A page that was closed meanwhile is nothing to worry about.
        let _ = request.respond(reply.into_response());
        shared.busy.fetch_sub(1, Ordering::SeqCst);
    });
}

/// What to send back.
struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Box<dyn Read + Send>,
    length: usize,
}

impl Reply {
    fn bytes(status: u16, mime: &str, bytes: Vec<u8>) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", mime.to_string())],
            length: bytes.len(),
            body: Box::new(std::io::Cursor::new(bytes)),
        }
    }

    fn json(value: &impl Serialize) -> Self {
        match serde_json::to_vec(value) {
            Ok(bytes) => Self::bytes(200, "application/json", bytes),
            Err(err) => Self::error(500, &err.to_string()),
        }
    }

    fn error(status: u16, message: &str) -> Self {
        let body = json!({ "message": message }).to_string();
        Self::bytes(status, "application/json", body.into_bytes())
    }

    fn into_response(self) -> Response<Box<dyn Read + Send>> {
        let headers = self
            .headers
            .into_iter()
            .chain([
                ("Cache-Control", "no-store".to_string()),
                ("X-Content-Type-Options", "nosniff".to_string()),
                // The address holds the code.
                ("Referrer-Policy", "no-referrer".to_string()),
            ])
            .filter_map(|(name, value)| Header::from_bytes(name, value).ok())
            .collect();
        Response::new(
            self.status.into(),
            headers,
            self.body,
            Some(self.length),
            None,
        )
    }
}

fn answer(app: &AppHandle, shared: &Shared, code: &str, request: &mut Request) -> Reply {
    if !header(request, "Host").is_some_and(|host| host_is_ours(&host)) {
        return Reply::error(403, "open this page by its address");
    }
    let url = request.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));

    // The pages themselves hold nothing private, so they can ask for the code.
    if matches!(
        path,
        "/" | "/remote" | "/stage" | "/lower" | "/screen" | "/captions"
    ) {
        return asset(app, "web.html");
    }
    if path.starts_with("/assets/") {
        return asset(app, path.trim_start_matches('/'));
    }

    let given = header(request, "X-Selah-Code").or_else(|| parameter(query, "code"));
    let from = request.remote_addr().map(|address| address.ip());
    if let Err(reply) = check_code(shared, code, given.as_deref(), from) {
        return reply;
    }

    let state = app.state::<AppState>();
    match (request.method(), path) {
        (Method::Get, "/api/live") => {
            let seen = parameter(query, "after").and_then(|after| after.parse().ok());
            let version = wait_for_news(shared, seen);
            let live = state.presentation.state();
            let Ok(settings) = state.settings() else {
                return Reply::error(500, "the settings could not be read");
            };
            let slides = live.current.iter().chain(&live.queue).chain(&live.history);
            allow(shared, slides, settings.presentation.files());
            Reply::json(&json!({
                "version": version,
                "now": chrono::Utc::now().timestamp_millis(),
                "live": live,
                "presentation": settings.presentation,
                "said": state.speech.notes().latest(chrono::Local::now(), CAPTIONS_FOR),
            }))
        }
        // One address per button, for a Stream Deck or another button box.
        (Method::Get, _) if path.starts_with("/do/") => {
            let Some(action) = LiveAction::named(&path["/do/".len()..]) else {
                return Reply::error(404, "there is no such button");
            };
            match tauri::async_runtime::block_on(action.run(app.clone())) {
                Ok(()) => Reply::json(&json!({ "done": true })),
                Err(err) => Reply::error(400, &err.to_string()),
            }
        }
        (Method::Get, "/media") => match parameter(query, "path").map(PathBuf::from) {
            Some(path) if lock(&shared.files).contains(&path) => {
                media(&path, header(request, "Range").as_deref())
            }
            _ => Reply::error(404, "this file is not being shown"),
        },
        (Method::Post, _) if path.starts_with("/api/run/") => {
            let mut body = String::new();
            // Nothing a page sends comes near this.
            let read = request
                .as_reader()
                .take(64 * 1024)
                .read_to_string(&mut body);
            let args = serde_json::from_str(&body).unwrap_or(Value::Null);
            if read.is_err() {
                return Reply::error(400, "this could not be read");
            }
            match run_command(app, shared, &path["/api/run/".len()..], &args) {
                Ok(value) => Reply::json(&value),
                Err(err) => Reply::error(400, &err.to_string()),
            }
        }
        _ => Reply::error(404, "there is nothing here"),
    }
}

/// The commands a phone may give. Everything else in Selah stays out of reach.
fn run_command(
    app: &AppHandle,
    shared: &Shared,
    name: &str,
    args: &Value,
) -> Result<Value, AppError> {
    let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_string);
    let needed = |key: &str| {
        text(key).ok_or_else(|| AppError::InvalidConfiguration(format!("{key} is missing")))
    };
    let state = app.state::<AppState>();
    let wait = tauri::async_runtime::block_on::<
        std::pin::Pin<Box<dyn std::future::Future<Output = Result<_, AppError>> + Send>>,
    >;
    let value = match name {
        "show_next_item" => json!(wait(Box::pin(live::show_next_item(
            app.clone(),
            app.state()
        )))?),
        "show_previous_item" => json!(wait(Box::pin(live::show_previous_item(
            app.clone(),
            app.state()
        )))?),
        "show_plan_slide" => json!(wait(Box::pin(live::show_plan_slide(
            needed("planId")?,
            text("slideId"),
            app.clone(),
            app.state(),
        )))?),
        "set_screen_mode" => {
            let mode: ScreenMode = serde_json::from_value(args["mode"].clone())
                .map_err(|_| AppError::InvalidConfiguration("mode is missing".to_string()))?;
            json!(wait(Box::pin(live::set_screen_mode(
                mode,
                app.clone(),
                app.state()
            )))?)
        }
        "show_payload" => {
            // A phone picks songs and passages from Selah; it must not be able
            // to name any file on this computer.
            let payload = needed("payload")?;
            use crate::plan::PlanReference::{PassageRef, SongRef};
            if !matches!(
                serde_json::from_str(&payload),
                Ok(SongRef { .. } | PassageRef { .. })
            ) {
                return Err(AppError::InvalidConfiguration(
                    "only songs and Bible passages can be shown from here".to_string(),
                ));
            }
            json!(wait(Box::pin(live::show_payload(
                needed("type")?,
                payload,
                app.clone(),
                app.state(),
            )))?)
        }
        "quick_search" => {
            let mut found = live::quick_search(needed("query")?, app.state())?;
            found.retain(|result| matches!(result.kind.as_str(), "song" | "scripture"));
            json!(found)
        }
        "get_presentation_state" => json!(state.presentation.state()),
        "is_presentation_open" => json!(state.display.is_open()),
        "list_displays" => json!(state.display.list_displays()?),
        "list_presentations" => json!(live::list_presentations(app.state())?),
        "get_plan" => {
            let plan = live::get_plan(needed("id")?, app.clone(), app.state())?;
            let slides = plan.entries.iter().flat_map(|entry| &entry.slides);
            allow(shared, slides, std::iter::empty());
            json!(plan)
        }
        "get_settings" => json!({ "presentation": state.settings()?.presentation }),
        _ => {
            return Err(AppError::InvalidConfiguration(
                "that cannot be done from here".to_string(),
            ))
        }
    };
    Ok(value)
}

/// Lets the pages read the files among what they are being told about.
fn allow<'a>(
    shared: &Shared,
    slides: impl Iterator<Item = &'a PresentationItem>,
    files: impl Iterator<Item = &'a str>,
) {
    let mut allowed = lock(&shared.files);
    let media = slides.flat_map(|slide| slide.payload.media_paths());
    allowed.extend(media.chain(files).map(PathBuf::from));
}

/// Waits until something changed since `seen`. Without it, answers at once.
fn wait_for_news(shared: &Shared, seen: Option<u64>) -> u64 {
    let version = lock(&shared.version);
    let Some(seen) = seen else {
        return *version;
    };
    let (version, _) = shared
        .news
        .wait_timeout_while(version, WAIT, |version| *version == seen)
        .unwrap_or_else(PoisonError::into_inner);
    *version
}

/// Lets a request through with the right code, and slows down guessing.
fn check_code(
    shared: &Shared,
    code: &str,
    given: Option<&str>,
    from: Option<IpAddr>,
) -> Result<(), Reply> {
    let Some(from) = from else {
        return Err(Reply::error(403, "this device is not known"));
    };
    let mut wrong = lock(&shared.wrong);
    wrong.retain(|_, (_, last)| last.elapsed() < LOCKOUT);
    if wrong.get(&from).is_some_and(|(tries, _)| *tries >= TRIES) {
        return Err(Reply::error(
            429,
            "too many wrong codes — try again in a minute",
        ));
    }
    if given == Some(code) {
        wrong.remove(&from);
        return Ok(());
    }
    // Asking without a code is how a page finds out that it needs one.
    if given.is_some() {
        let entry = wrong.entry(from).or_insert((0, Instant::now()));
        *entry = (entry.0 + 1, Instant::now());
    }
    Err(Reply::error(401, "the code is not right"))
}

/// Only `localhost` or a plain address. A website that points its own name at
/// this computer to get at Selah from a browser here is turned away.
fn host_is_ours(host: &str) -> bool {
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    name == "localhost" || name.parse::<std::net::Ipv4Addr>().is_ok()
}

fn header(request: &Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|header| header.field.equiv(name))
        .map(|header| header.value.to_string())
}

/// A decoded value from the part of an address after `?`.
fn parameter(query: &str, name: &str) -> Option<String> {
    let url = tauri::Url::parse(&format!("http://selah/?{query}")).ok()?;
    let found = url.query_pairs().find(|(key, _)| key == name)?;
    Some(found.1.into_owned())
}

/// A file of the interface, built into the application.
fn asset(app: &AppHandle, path: &str) -> Reply {
    match app.asset_resolver().get(path.to_string()) {
        Some(asset) => Reply::bytes(200, &asset.mime_type, asset.bytes),
        None => Reply::error(404, "there is nothing here"),
    }
}

/// A picture, video or sound. Players ask for videos part by part.
fn media(path: &Path, range: Option<&str>) -> Reply {
    let opened = File::open(path).and_then(|file| Ok((file.metadata()?.len(), file)));
    let Ok((size, mut file)) = opened else {
        return Reply::error(404, "this file has been moved or deleted");
    };
    let part = range.and_then(|range| wanted_part(range, size));
    let (start, length) = part.unwrap_or((0, size));
    if file.seek(SeekFrom::Start(start)).is_err() {
        return Reply::error(500, "this file could not be read");
    }
    let mut headers = vec![
        ("Content-Type", mime(path).to_string()),
        ("Accept-Ranges", "bytes".to_string()),
        // A drawing opened by itself must not run anything.
        ("Content-Security-Policy", "default-src 'none'".to_string()),
    ];
    if part.is_some() {
        let end = start + length - 1;
        headers.push(("Content-Range", format!("bytes {start}-{end}/{size}")));
    }
    Reply {
        status: if part.is_some() { 206 } else { 200 },
        headers,
        body: Box::new(file.take(length)),
        length: length as usize,
    }
}

/// Start and length of the part asked for by a `Range` header.
fn wanted_part(range: &str, size: u64) -> Option<(u64, u64)> {
    let (first, last) = range.strip_prefix("bytes=")?.split_once('-')?;
    let (start, end) = if first.is_empty() {
        let tail: u64 = last.parse().ok()?;
        (size.saturating_sub(tail), size)
    } else {
        let end = last
            .parse::<u64>()
            .map_or(size, |last| last.saturating_add(1));
        (first.parse().ok()?, end.min(size))
    };
    (start < end).then(|| (start, (end - start).min(MAX_PART)))
}

fn mime(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: IpAddr = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);

    fn status(shared: &Shared, given: Option<&str>) -> u16 {
        check_code(shared, "123456", given, Some(HOME))
            .err()
            .map_or(200, |reply| reply.status)
    }

    #[test]
    fn guessing_the_code_is_stopped() {
        let shared = Shared::default();
        assert_eq!(status(&shared, None), 401);
        assert_eq!(status(&shared, Some("123456")), 200);
        for _ in 0..TRIES {
            assert_eq!(status(&shared, Some("000000")), 401);
        }
        assert_eq!(status(&shared, Some("123456")), 429);
    }

    #[test]
    fn a_page_waits_for_news() {
        let shared = Arc::new(Shared::default());
        assert_eq!(wait_for_news(&shared, None), 0);
        let waiting = std::thread::spawn({
            let shared = shared.clone();
            move || wait_for_news(&shared, Some(0))
        });
        std::thread::sleep(Duration::from_millis(50));
        *lock(&shared.version) += 1;
        shared.news.notify_all();
        assert_eq!(waiting.join().unwrap(), 1);
        // It missed something, so it is told at once.
        assert_eq!(wait_for_news(&shared, Some(0)), 1);
    }

    #[test]
    fn only_plain_addresses_are_answered() {
        for host in ["localhost:7070", "127.0.0.1", "192.168.1.20:7071"] {
            assert!(host_is_ours(host), "{host}");
        }
        for host in ["evil.example:7070", "localhost.evil.example", ""] {
            assert!(!host_is_ours(host), "{host}");
        }
    }

    #[test]
    fn a_video_is_sent_in_parts() {
        assert_eq!(wanted_part("bytes=0-", 100), Some((0, 100)));
        assert_eq!(wanted_part("bytes=10-19", 100), Some((10, 10)));
        assert_eq!(wanted_part("bytes=-5", 100), Some((95, 5)));
        assert_eq!(wanted_part("bytes=0-", MAX_PART * 3), Some((0, MAX_PART)));
        assert_eq!(wanted_part("bytes=200-", 100), None);
        assert_eq!(wanted_part("lines=1-2", 100), None);
    }

    #[test]
    fn addresses_are_decoded() {
        let query = "code=1&path=%2Fhome%2Fa%20b.png";
        assert_eq!(parameter(query, "path").unwrap(), "/home/a b.png");
        assert_eq!(parameter(query, "after"), None);
    }
}
