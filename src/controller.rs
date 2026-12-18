//! The inspector's message controller: the OpenIDEA port of `InspectorController` in
//! `testfly/extensions/intellij-mobile-inspector`. It handles the JSON messages the inspector
//! page sends (`web/inspector.js`, shared with the VS Code extension) against mobilecli and
//! posts the answers back to the `inspector` web view.

use crate::mobilecli::{MobileCli, RpcError};
use openidea_plugin::host::{self, Command};
use openidea_plugin::Error;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// The tool-window web view the page messages belong to.
pub const VIEW_INSPECTOR: &str = "inspector";
/// The `[[contributes.webTabs]]` id of the same page opened as an editor tab.
pub const TAB_ID: &str = "inspector-tab";
/// The single key the editor tab is opened with (reopening it focuses the existing tab).
pub const TAB_KEY: &str = "main";
pub const DEFAULT_SERVER_URL: &str = "http://localhost:12000";

/// The plugin settings the controller reads on every message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub server_url: String,
    pub auto_start: bool,
    pub auto_refresh: bool,
}

impl Settings {
    pub fn load() -> Self {
        let server_url = host::setting_string("serverUrl")
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| DEFAULT_SERVER_URL.to_owned());
        Self {
            server_url,
            auto_start: host::setting_bool("autoStart").unwrap_or(true),
            auto_refresh: host::setting_bool("autoRefreshAfterAction").unwrap_or(true),
        }
    }
}

#[derive(Default)]
pub struct Controller {
    device: Option<Value>,
    screen: Option<Value>,
    /// mobilecli's agent is up for this device: tree and screenshot can run together.
    warm: bool,
    /// The last screenshot that worked, kept when a later capture fails.
    last_shot: String,
    /// Why the last capture fell back, shown next to the status.
    shot_note: String,
    /// Stopped from the panel: no auto-start until it is started from the panel again.
    server_stopped: bool,
    /// A device chosen from the Devices view, selected on the next listing.
    wanted: Option<String>,
    /// The mobilecli server this plugin started, if any.
    server_child: Option<host::Child>,
    /// Where the answers to the message being handled go: `None` = the tool-window web
    /// view, `Some(key)` = the inspector editor tab with that key.
    reply_tab: Option<String>,
}

impl Controller {
    /// Selects this device the next time the devices are listed (the Devices view's Inspect).
    pub fn want(&mut self, device_id: &str) {
        self.wanted = Some(device_id.to_owned());
    }

    /// One message from the inspector tool-window page, as JSON text.
    pub fn handle_message(&mut self, json_text: &str) {
        self.reply_tab = None;
        self.dispatch(json_text);
    }

    /// One message from the inspector page opened as an editor web tab with `key`.
    pub fn handle_tab_message(&mut self, key: &str, json_text: &str) {
        self.reply_tab = Some(key.to_owned());
        self.dispatch(json_text);
        self.reply_tab = None;
    }

    fn dispatch(&mut self, json_text: &str) {
        let Ok(m) = serde_json::from_str::<Value>(json_text) else { return };
        let settings = Settings::load();
        let message_type = m.get("type").and_then(Value::as_str).unwrap_or("");
        match message_type {
            "ready" | "devices" => {
                if let Err(e) = self.load_devices(&settings) {
                    self.post_error(&e);
                }
            }
            "selectDevice" => {
                let id = text_of(&m, "id");
                if let Err(e) = self.select_device(&id, &settings) {
                    self.post_error(&e);
                }
            }
            "refresh" => {
                let quiet = m.get("quiet").and_then(Value::as_bool).unwrap_or(false);
                if let Err(e) = self.refresh(quiet, &settings) {
                    self.post_error(&e);
                }
            }
            "server" => {
                let result = if text_of(&m, "action") == "start" {
                    self.start_server(&settings)
                } else {
                    self.stop_server(&settings)
                };
                if let Err(e) = result {
                    self.post_error(&e);
                }
            }
            "snapshotText" => {
                let result = self.require_device().and_then(|id| {
                    MobileCli::new(&settings.server_url).snapshot_text(&id, 15000)
                });
                match result {
                    Ok(text) => self.post(json!({ "type": "snapshotText", "text": text })),
                    Err(e) => self.post_error(&e),
                }
            }
            "tap" => self.act(&settings, |cli, id| cli.tap(id, num(&m, "x"), num(&m, "y"))),
            "longPress" => self.act(&settings, |cli, id| cli.long_press(id, num(&m, "x"), num(&m, "y"))),
            "text" => {
                let text = text_of(&m, "text");
                self.act(&settings, move |cli, id| cli.type_text(id, &text));
            }
            "tapType" => {
                let (x, y, text) = (num(&m, "x"), num(&m, "y"), text_of(&m, "text"));
                self.act(&settings, move |cli, id| {
                    cli.tap(id, x, y)?;
                    sleep_ms(300); // let the field take focus
                    cli.type_text(id, &text)
                });
            }
            "button" => {
                let button = text_of(&m, "button");
                self.act(&settings, move |cli, id| cli.press_button(id, &button));
            }
            "swipe" => {
                let has_points = ["x1", "y1", "x2", "y2"].iter().all(|k| m.get(*k).is_some());
                if has_points {
                    let (x1, y1, x2, y2) = (num(&m, "x1"), num(&m, "y1"), num(&m, "x2"), num(&m, "y2"));
                    self.act(&settings, move |cli, id| cli.swipe(id, x1, y1, x2, y2));
                } else {
                    let direction = text_of(&m, "direction");
                    let screen = self.screen.clone();
                    self.act(&settings, move |cli, id| {
                        let size = match screen {
                            Some(s) => s,
                            None => cli.screen_size(id, 8000)?,
                        };
                        let w = size.get("width").and_then(Value::as_f64).unwrap_or(0.0);
                        let h = size.get("height").and_then(Value::as_f64).unwrap_or(0.0);
                        let (cx, cy, dx, dy) = (w / 2.0, h / 2.0, w / 4.0, h / 4.0);
                        match direction.as_str() {
                            "up" => cli.swipe(id, cx, cy + dy, cx, cy - dy),
                            "down" => cli.swipe(id, cx, cy - dy, cx, cy + dy),
                            "left" => cli.swipe(id, cx + dx, cy, cx - dx, cy),
                            _ => cli.swipe(id, cx - dx, cy, cx + dx, cy),
                        }
                    });
                }
            }
            "copy" => {
                let text = text_of(&m, "text");
                if let Err(Error::Denied(cap)) = host::copy_to_clipboard(&text) {
                    self.post_error(&RpcError::denied(format!(
                        "Copying needs the {cap} permission. Allow it in Settings › Plugins › TestFly for OpenIDEA."
                    )));
                }
            }
            // "resolved" (code vision locator counts) and unknown messages are ignored.
            _ => {}
        }
    }

    // ---------------------------------------------------------------- server & devices

    fn load_devices(&mut self, settings: &Settings) -> Result<(), RpcError> {
        self.status("connecting", "Connecting to mobilecli…");
        let cli = MobileCli::new(&settings.server_url);
        let allow_start = settings.auto_start && !self.server_stopped;
        let version = self.ensure_server(&cli, Duration::from_secs(15), allow_start)?;
        self.post(json!({ "type": "server", "running": true, "version": version }));
        let devices = cli.online_devices()?;
        self.post(json!({ "type": "devices", "devices": devices.clone(), "version": version }));

        let wanted = self.wanted.take().or_else(|| {
            self.device.as_ref().and_then(|d| d.get("id")).and_then(Value::as_str).map(str::to_owned)
        });
        let keep = devices
            .iter()
            .find(|d| {
                wanted.as_deref().is_some_and(|w| d.get("id").and_then(Value::as_str) == Some(w))
            })
            .cloned()
            .or_else(|| (devices.len() == 1).then(|| devices[0].clone()));
        if let Some(device) = keep {
            self.select_with(device, settings)
        } else {
            self.status(
                "idle",
                if devices.is_empty() {
                    "No online device. Boot a simulator or emulator, then press refresh."
                } else {
                    "Choose a device."
                },
            );
            Ok(())
        }
    }

    fn select_device(&mut self, id: &str, settings: &Settings) -> Result<(), RpcError> {
        let cli = MobileCli::new(&settings.server_url);
        let devices = cli.online_devices()?;
        let Some(device) = devices
            .into_iter()
            .find(|d| d.get("id").and_then(Value::as_str) == Some(id))
        else {
            return Err(RpcError::rpc(format!("Device {id} is not online any more.")));
        };
        self.select_with(device, settings)
    }

    fn select_with(&mut self, device: Value, settings: &Settings) -> Result<(), RpcError> {
        self.device = Some(device.clone());
        self.screen = None;
        self.warm = false;
        self.post(json!({ "type": "device", "device": device }));
        self.refresh(false, settings)
    }

    fn start_server(&mut self, settings: &Settings) -> Result<(), RpcError> {
        self.server_stopped = false;
        self.status("connecting", "Starting mobilecli server…");
        let cli = MobileCli::new(&settings.server_url);
        if cli.version().is_ok() {
            return self.load_devices(settings);
        }
        if !cli.is_loopback() {
            return Err(RpcError::unreachable(format!(
                "Only a local mobilecli server can be started; start the one at {} on its host.",
                cli.server_url()
            )));
        }
        self.server_child = None; // a server this client started earlier that no longer answers
        self.spawn_server(&cli, Duration::from_secs(15))?;
        self.load_devices(settings)
    }

    fn stop_server(&mut self, settings: &Settings) -> Result<(), RpcError> {
        self.server_stopped = true;
        self.status("loading", "Stopping mobilecli server…");
        let cli = MobileCli::new(&settings.server_url);
        cli.shutdown_server()?;
        self.server_child = None; // the process exits by itself after server.shutdown
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut stopped = false;
        while Instant::now() < deadline {
            match cli.version() {
                Err(e) if e.unreachable => {
                    stopped = true;
                    break;
                }
                Err(e) => return Err(e),
                Ok(_) => sleep_ms(200),
            }
        }
        if !stopped {
            return Err(RpcError::rpc(format!(
                "mobilecli server at {} still answers after server.shutdown",
                cli.server_url()
            )));
        }
        self.device = None;
        self.screen = None;
        self.warm = false;
        self.post(json!({ "type": "server", "running": false, "version": "" }));
        self.post(json!({ "type": "devices", "devices": [], "version": "" }));
        self.status("idle", "mobilecli server stopped. Start it from the Server button.");
        Ok(())
    }

    fn ensure_server(&mut self, cli: &MobileCli, timeout: Duration, allow_start: bool) -> Result<String, RpcError> {
        match cli.version() {
            Ok(version) => Ok(version),
            Err(e) => {
                if !e.unreachable || !allow_start || !cli.is_loopback() {
                    return Err(e);
                }
                if self.child_alive() {
                    return Err(e);
                }
                self.server_child = None;
                self.spawn_server(cli, timeout)
            }
        }
    }

    fn spawn_server(&mut self, cli: &MobileCli, timeout: Duration) -> Result<String, RpcError> {
        let port = cli.port();
        let listen = format!("localhost:{port}");
        let command = || Command::new("mobilecli").args(["server", "start", "--listen", &listen]);
        // adb 37.x on macOS can abort in its mDNS zero-config thread, taking every Android
        // action down with it; ADB_MDNS=0 keeps the adb server the spawned mobilecli starts alive.
        // The host refuses to replace an existing variable: respect a user's own ADB_MDNS.
        let mut started = host::start(&command().env("ADB_MDNS", "0"), None);
        if matches!(&started, Err(error) if error.to_string().contains("ADB_MDNS")) {
            started = host::start(&command(), None);
        }
        match started {
            Ok(child) => self.server_child = Some(child),
            Err(Error::Denied(_)) => {
                return Err(RpcError::denied(
                    "Starting the mobilecli server needs the 'process:mobilecli' permission. Allow it in Settings › Plugins › TestFly for OpenIDEA, or run 'mobilecli server start' yourself.",
                ));
            }
            Err(Error::NotFound(_)) => {
                return Err(RpcError::rpc(
                    "mobilecli was not found. Install mobilecli (https://github.com/mobile-next/mobilecli) or pick its executable in Settings › Plugins › TestFly for OpenIDEA.",
                ));
            }
            Err(other) => {
                return Err(RpcError::rpc(format!(
                    "Could not run 'mobilecli server start': {other}. Install mobilecli or pick its executable in Settings › Plugins › TestFly for OpenIDEA."
                )));
            }
        }
        let deadline = Instant::now() + timeout;
        loop {
            match cli.version() {
                Ok(version) => return Ok(version),
                Err(e) => {
                    if !e.unreachable {
                        return Err(e);
                    }
                    if !self.child_alive() {
                        return Err(RpcError::unreachable(format!(
                            "'mobilecli server start' exited before answering at {} (is port {port} in use?).",
                            cli.server_url()
                        )));
                    }
                    if Instant::now() >= deadline {
                        return Err(RpcError::unreachable(format!(
                            "mobilecli server did not answer at {} in time.",
                            cli.server_url()
                        )));
                    }
                    sleep_ms(250);
                }
            }
        }
    }

    fn child_alive(&mut self) -> bool {
        let Some(child) = self.server_child.as_ref() else { return false };
        match child.poll(1) {
            Ok(chunk) => chunk.status.is_none(),
            Err(_) => false,
        }
    }

    // ---------------------------------------------------------------- screen

    /// quiet: a Live refresh, which neither dims the screen nor reports progress.
    fn refresh(&mut self, quiet: bool, settings: &Settings) -> Result<(), RpcError> {
        let id = self.require_device()?;
        if !quiet {
            self.status("loading", &format!("Reading {}…", self.device_name()));
        }
        // While a task is open the call may run for up to 60 s instead of 5 s.
        let task = host::begin_task("TestFly Mobile Inspector", true);
        let started = Instant::now();
        let cli = MobileCli::new(&settings.server_url);
        if self.screen.is_none() {
            self.screen = Some(cli.screen_size(&id, 8000)?);
        }
        let (elements, screenshot) = if self.warm {
            // The picture is shown as soon as it arrives, the tree follows.
            let shot = self.capture(&cli, &id, quiet)?;
            if !quiet {
                self.post(json!({ "type": "shot", "screenshot": shot }));
            }
            let elements = cli.dump(&id, 30000)?;
            (elements, shot)
        } else {
            // The tree first: on iOS it also starts mobilecli's agent, which the screenshot reuses.
            let elements = cli.dump(&id, 30000)?;
            let shot = self.capture(&cli, &id, quiet)?;
            self.warm = true;
            (elements, shot)
        };
        drop(task);
        self.post(json!({
            "type": "screen",
            "screenshot": screenshot,
            "device": self.device.clone(),
            "screen": self.screen.clone(),
            "elements": elements,
            "ms": started.elapsed().as_millis() as u64,
            "quiet": quiet,
            "note": self.shot_note,
        }));
        Ok(())
    }

    fn act(&mut self, settings: &Settings, action: impl FnOnce(&MobileCli, &str) -> Result<(), RpcError>) {
        let result = self.run_action(settings, action);
        if let Err(e) = result {
            self.post_error(&e);
        }
    }

    fn run_action(
        &mut self,
        settings: &Settings,
        action: impl FnOnce(&MobileCli, &str) -> Result<(), RpcError>,
    ) -> Result<(), RpcError> {
        let id = self.require_device()?;
        let cli = MobileCli::new(&settings.server_url);
        let task = host::begin_task("TestFly Mobile Inspector", true);
        action(&cli, &id)?;
        drop(task);
        if settings.auto_refresh {
            sleep_ms(300); // let the UI settle (animations, navigation)
            self.refresh(false, settings)
        } else {
            let name = self.device_name();
            self.status("ok", &format!("{name} · done; press Refresh to read the screen"));
            Ok(())
        }
    }

    /// A screenshot that survives a flaky capture: retried, and when it still fails (adb server
    /// restarting, screen off, a protected window) the tree is still shown over the last picture.
    fn capture(&mut self, cli: &MobileCli, id: &str, quiet: bool) -> Result<String, RpcError> {
        let mut last = None;
        for attempt in 0..3 {
            match cli.screenshot(id, 12000) {
                Ok(shot) if !shot.is_empty() => {
                    self.last_shot = shot.clone();
                    self.shot_note.clear();
                    return Ok(shot);
                }
                Ok(_) => return Ok(self.last_shot.clone()),
                Err(e) if e.unreachable || e.denied => return Err(e),
                Err(e) => {
                    last = Some(e);
                    if attempt < 2 {
                        sleep_ms(700);
                    }
                }
            }
        }
        let reason = last.map(|e| e.message).unwrap_or_default();
        self.shot_note = format!(
            "no screenshot ({reason}) - unlock the screen or run `adb kill-server && adb start-server`"
        );
        Ok(self.last_shot.clone())
    }

    fn require_device(&self) -> Result<String, RpcError> {
        self.device
            .as_ref()
            .and_then(|d| d.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| RpcError::rpc("Choose a device first."))
    }

    fn device_name(&self) -> String {
        self.device
            .as_ref()
            .and_then(|d| d.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("Device")
            .to_owned()
    }

    // ---------------------------------------------------------------- output

    fn status(&self, state: &str, message: &str) {
        self.post(json!({ "type": "status", "state": state, "message": message }));
    }

    fn post(&self, message: Value) {
        let text = message.to_string();
        let sent = match &self.reply_tab {
            Some(key) => host::post_tab_message(TAB_ID, key, &text),
            None => host::post_view_message(VIEW_INSPECTOR, &text),
        };
        let _ = sent;
    }

    fn post_error(&mut self, error: &RpcError) {
        if error.unreachable {
            self.post(json!({ "type": "server", "running": false, "version": "" }));
        }
        self.post(json!({
            "type": "error",
            "message": error.message,
            "unreachable": error.unreachable,
        }));
    }

    // ---------------------------------------------------------------- Devices view & commands

    /// Server version and every device mobilecli knows, online or not (for the Devices view).
    pub fn devices_snapshot(&mut self) -> Result<(String, Vec<Value>), RpcError> {
        let settings = Settings::load();
        let cli = MobileCli::new(&settings.server_url);
        let version = cli.version()?;
        let devices = cli.all_devices()?;
        Ok((version, devices))
    }

    /// Starts a local mobilecli server from the Devices view (whatever the auto-start setting says).
    pub fn start_server_from_view(&mut self) -> Result<(), RpcError> {
        self.server_stopped = false;
        let settings = Settings::load();
        let cli = MobileCli::new(&settings.server_url);
        if cli.version().is_ok() {
            return Ok(());
        }
        if !cli.is_loopback() {
            return Err(RpcError::unreachable(format!(
                "Only a local mobilecli server can be started; start the one at {} on its host.",
                cli.server_url()
            )));
        }
        self.server_child = None;
        self.spawn_server(&cli, Duration::from_secs(15)).map(|_| ())
    }

    pub fn boot_device(&mut self, device_id: &str) -> Result<(), RpcError> {
        let settings = Settings::load();
        let cli = MobileCli::new(&settings.server_url);
        let _task = host::begin_task("Booting device", true);
        cli.boot(device_id, 55000)
    }

    pub fn shutdown_device(&mut self, device_id: &str) -> Result<(), RpcError> {
        let settings = Settings::load();
        let cli = MobileCli::new(&settings.server_url);
        let _task = host::begin_task("Shutting down device", true);
        cli.shutdown(device_id, 55000)
    }
}

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn num(m: &Value, key: &str) -> f64 {
    m.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn text_of(m: &Value, key: &str) -> String {
    m.get(key).and_then(Value::as_str).unwrap_or("").to_owned()
}
