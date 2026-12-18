//! TestFly for OpenIDEA: the TestFly Mobile Inspector (an iOS/Android screen and UI-tree
//! inspector driven by mobilecli's JSON-RPC server), a Devices tool window, TestFly file
//! templates and snippets, an agent skill and TestFly Maven/Gradle run targets.
//!
//! The inspector page (`web/`) is the same webview UI as the TestFly Inspector VS Code
//! extension and the IntelliJ plugin (`testfly/extensions/*`); this crate is the OpenIDEA
//! host side: it bridges the page's messages to mobilecli over `host::fetch` and manages
//! the local mobilecli server process.

mod controller;
mod mobilecli;

use controller::{Controller, TAB_ID, TAB_KEY, VIEW_INSPECTOR};
use openidea_plugin::views::{Body, Button, ListItem, View, ViewEvent, Viewport, Views, WebTab};
use openidea_plugin::{Error, Event, Invocation, NotificationLevel, Plugin, host, register_plugin};

/// The TestFly documentation, opened by the "TestFly: Open Documentation" command.
pub const DOCS_URL: &str = "https://testfly.dev/docs";

/// The Devices view (the second tab of the TestFly tool window).
pub const VIEW_DEVICES: &str = "devices";

#[derive(Default)]
pub struct Main {
    controller: Controller,
}

/// The device id carried by a Devices-view item key (`device:<id>`).
pub fn device_from_key(key: &str) -> Option<&str> {
    key.strip_prefix("device:").filter(|id| !id.is_empty())
}

fn device_key(device: &serde_json::Value) -> Option<String> {
    let id = device.get("id").and_then(|v| v.as_str()).filter(|id| !id.is_empty())?;
    Some(format!("device:{id}"))
}

impl Main {
    fn render_devices(&mut self) -> View {
        match self.controller.devices_snapshot() {
            Ok((version, devices)) => {
                let mut items = Vec::new();
                for device in &devices {
                    let Some(key) = device_key(device) else { continue };
                    let id = device.get("id").and_then(|v| v.as_str()).unwrap_or("");
                    let name = device
                        .get("name")
                        .and_then(|v| v.as_str())
                        .filter(|n| !n.is_empty())
                        .unwrap_or(id);
                    let detail: Vec<&str> = ["platform", "type", "state"]
                        .iter()
                        .filter_map(|k| device.get(*k).and_then(|v| v.as_str()).filter(|s| !s.is_empty()))
                        .collect();
                    items.push(ListItem::new(&key, name).detail(&detail.join(" · ")));
                }
                if items.is_empty() {
                    return View::message("No devices found. Boot a simulator or emulator, then press Refresh.")
                        .button(Button::new("refresh", "Refresh").icon("refresh"))
                        .status(&format!("mobilecli {version} · no devices"));
                }
                View::new(Body::List(items))
                    .button(Button::new("refresh", "Refresh").icon("refresh"))
                    .status(&format!("mobilecli {version} · {} devices", devices.len()))
            }
            Err(error) => {
                let mut view = View::message(&format!(
                    "mobilecli is not reachable.\n\n{}\n\nStart the mobilecli server, then press Refresh. Right-click a device to Boot or Shut it down; double-click one to inspect it.",
                    error.message
                ))
                .button(Button::new("refresh", "Refresh").icon("refresh"));
                if !error.denied {
                    view = view.button(Button::new("start", "Start Server"));
                }
                view
            }
        }
    }

    fn device_command(&mut self, id: &str, arg: Option<&str>) -> Result<Option<String>, Error> {
        let device = arg
            .and_then(device_from_key)
            .ok_or_else(|| Error::Invalid(format!("{id} needs a device from the Devices view.")))?;
        let result = if id == "boot-device" {
            self.controller.boot_device(device)
        } else {
            self.controller.shutdown_device(device)
        };
        result.map_err(|e| Error::Failed(e.message))?;
        host::refresh_view(VIEW_DEVICES);
        Ok(None)
    }
}

impl Plugin for Main {
    fn activate(&mut self, _ctx: &openidea_plugin::Context) -> Result<(), Error> {
        Ok(())
    }

    fn run_command(&mut self, id: &str, _ctx: &Invocation, arg: Option<&str>) -> Result<Option<String>, Error> {
        match id {
            "open-inspector" => {
                host::reveal_view(VIEW_INSPECTOR)?;
                Ok(None)
            }
            "open-inspector-tab" => {
                host::open_web_tab(&WebTab::new(TAB_ID, TAB_KEY, "Mobile Inspector"))?;
                Ok(None)
            }
            "docs" => {
                host::open_url(DOCS_URL)?;
                Ok(None)
            }
            "boot-device" | "shutdown-device" => self.device_command(id, arg),
            _ => Err(Error::NotFound(format!("command {id}"))),
        }
    }

    fn handle_events(&mut self, _events: &[Event], _ctx: &Invocation) {}
}

impl Views for Main {
    fn render(&mut self, view: &str, _viewport: Option<Viewport>, _ctx: &Invocation) -> Result<View, Error> {
        match view {
            VIEW_DEVICES => Ok(self.render_devices()),
            // The inspector is a web view: the IDE shows its page, not a rendered view.
            VIEW_INSPECTOR => Ok(View::message("The TestFly Mobile Inspector opens in its web view.")),
            other => Err(Error::NotFound(other.to_owned())),
        }
    }

    fn handle(&mut self, view: &str, event: ViewEvent, _ctx: &Invocation) -> Result<(), Error> {
        // The inspector also opens as an editor web tab (`inspector-tab`); its messages carry
        // the tab key and the answers must go back to that same tab, not to the tool window.
        if let Some(message) = event.tab_message() {
            if view == TAB_ID {
                self.controller.handle_tab_message(&message.key, &message.text);
            }
            return Ok(());
        }
        if event.tab_visibility().is_some() || event.tab_closed().is_some() {
            return Ok(());
        }
        match view {
            VIEW_INSPECTOR => {
                if let ViewEvent::Message(text) = event {
                    self.controller.handle_message(&text);
                }
            }
            VIEW_DEVICES => match event {
                ViewEvent::Button(id) if id == "refresh" => host::refresh_view(VIEW_DEVICES),
                ViewEvent::Button(id) if id == "start" => {
                    if let Err(error) = self.controller.start_server_from_view() {
                        host::notify(NotificationLevel::Error, "TestFly for OpenIDEA", &error.message);
                    }
                    host::refresh_view(VIEW_DEVICES);
                }
                ViewEvent::Activate(key) => {
                    if let Some(device) = device_from_key(&key) {
                        self.controller.want(device);
                        host::reveal_view(VIEW_INSPECTOR)?;
                        host::refresh_view(VIEW_DEVICES);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
}

register_plugin!(Main, views);

#[cfg(test)]
mod tests {
    use super::*;
    use openidea_plugin::mock::MockHost;
    use serde_json::{Value, json};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Installs a mock host whose `fetch` answers like a mobilecli JSON-RPC server; the returned
    /// list records every RPC method the plugin called.
    fn install_fake_mobilecli(devices: Value) -> (MockHost, Rc<RefCell<Vec<String>>>) {
        let mock = MockHost::install().with_capabilities(&["net:localhost", "clipboard"]);
        let calls = Rc::new(RefCell::new(Vec::<String>::new()));
        let seen = calls.clone();
        let devices = Rc::new(RefCell::new(devices));
        mock.on_fetch(move |request| {
            let body: Value = serde_json::from_slice(request.body.as_deref().unwrap_or_default()).unwrap_or(Value::Null);
            let method = body["method"].as_str().unwrap_or("").to_owned();
            seen.borrow_mut().push(method.clone());
            let result = match method.as_str() {
                "server.info" => json!({"version": "9.9.9"}),
                "devices.list" => json!({"devices": devices.borrow().clone()}),
                "device.info" => json!({"device": {"screenSize": {"width": 1080, "height": 2400, "scale": 2.75}}}),
                "device.dump.ui" => json!({"elements": [{"ref": "@e1", "text": "Sign in"}]}),
                "device.screenshot" => json!({"data": "data:image/jpeg;base64,AAAA"}),
                "device.dump.ui.text" => json!({"text": "@e1 Sign in"}),
                _ => json!(null),
            };
            let reply = json!({"jsonrpc": "2.0", "id": 1, "result": result});
            Ok(openidea_plugin::HttpResponse {
                status: 200,
                headers: vec![("Content-Type".into(), "application/json".into())],
                body: reply.to_string().into_bytes(),
            })
        });
        mock.set_setting("serverUrl", r#""http://localhost:12000""#);
        (mock, calls)
    }

    fn messages(mock: &MockHost) -> Vec<Value> {
        mock.view_messages()
            .into_iter()
            .filter(|(view, _)| view == VIEW_INSPECTOR)
            .filter_map(|(_, text)| serde_json::from_str::<Value>(&text).ok())
            .collect()
    }

    fn message_types(mock: &MockHost) -> Vec<String> {
        messages(mock).iter().filter_map(|m| m["type"].as_str().map(str::to_owned)).collect()
    }

    #[test]
    fn device_keys_round_trip() {
        assert_eq!(device_from_key("device:emulator-5554"), Some("emulator-5554"));
        assert_eq!(device_from_key("device:ios:ABC-123"), Some("ios:ABC-123"));
        assert_eq!(device_from_key("device:"), None);
        assert_eq!(device_from_key("other:x"), None);
    }

    #[test]
    fn ready_lists_devices_and_reads_the_only_online_screen() {
        let devices = json!([
            {"id": "emulator-5554", "name": "Pixel 8", "platform": "android", "type": "emulator", "state": "online"},
            {"id": "offline-1", "name": "iPhone 15", "platform": "ios", "type": "simulator", "state": "offline"}
        ]);
        let (mock, calls) = install_fake_mobilecli(devices);
        let mut controller = Controller::default();
        controller.handle_message(r#"{"type":"ready"}"#);

        let posted = messages(&mock);
        let types: Vec<&str> = posted.iter().filter_map(|m| m["type"].as_str()).collect();
        assert!(types.contains(&"server"), "{types:?}");
        assert!(types.contains(&"devices"), "{types:?}");
        assert!(types.contains(&"device"), "{types:?}");
        assert!(types.contains(&"screen"), "{types:?}");

        let server = posted.iter().find(|m| m["type"] == "server").unwrap();
        assert_eq!(server["running"], true);
        assert_eq!(server["version"], "9.9.9");

        let list = posted.iter().find(|m| m["type"] == "devices").unwrap();
        assert_eq!(list["devices"].as_array().unwrap().len(), 1, "only online devices are listed");

        let screen = posted.iter().find(|m| m["type"] == "screen").unwrap();
        assert_eq!(screen["screenshot"], "data:image/jpeg;base64,AAAA");
        assert_eq!(screen["screen"]["width"], 1080);
        assert_eq!(screen["elements"][0]["ref"], "@e1");

        let seen = calls.borrow();
        assert!(seen.contains(&"device.dump.ui".to_owned()), "{seen:?}");
        assert!(seen.contains(&"device.screenshot".to_owned()), "{seen:?}");
        assert!(seen.contains(&"device.info".to_owned()), "{seen:?}");
    }

    #[test]
    fn tap_triggers_read_again_and_copies_to_the_clipboard() {
        let devices = json!([
            {"id": "emulator-5554", "name": "Pixel 8", "platform": "android", "type": "emulator", "state": "online"}
        ]);
        let (mock, calls) = install_fake_mobilecli(devices);
        let mut controller = Controller::default();
        controller.handle_message(r#"{"type":"ready"}"#);
        let before = message_types(&mock).iter().filter(|t| *t == "screen").count();
        calls.borrow_mut().clear();

        controller.handle_message(r#"{"type":"tap","x":10.4,"y":20.6}"#);
        let tap = calls.borrow().iter().filter(|m| *m == "device.io.tap").count();
        assert_eq!(tap, 1);
        let after = message_types(&mock).iter().filter(|t| *t == "screen").count();
        assert_eq!(after, before + 1, "the screen is read again after a tap");

        controller.handle_message(r#"{"type":"copy","text":"id=login","label":"selector"}"#);
        assert_eq!(mock.clipboard().as_deref(), Some("id=login"));
    }

    #[test]
    fn auto_refresh_off_only_reports_done() {
        let devices = json!([
            {"id": "emulator-5554", "name": "Pixel 8", "platform": "android", "type": "emulator", "state": "online"}
        ]);
        let (mock, _calls) = install_fake_mobilecli(devices);
        mock.set_setting("autoRefreshAfterAction", "false");
        let mut controller = Controller::default();
        controller.handle_message(r#"{"type":"ready"}"#);
        let before = message_types(&mock).iter().filter(|t| *t == "screen").count();

        controller.handle_message(r#"{"type":"button","button":"BACK"}"#);
        assert_eq!(message_types(&mock).iter().filter(|t| *t == "screen").count(), before);
        let posted = messages(&mock);
        let status = posted.iter().rev().find(|m| m["type"] == "status" && m["state"] == "ok").unwrap();
        assert!(status["message"].as_str().unwrap().contains("Pixel 8"));
    }

    #[test]
    fn action_without_a_device_reports_an_error() {
        let (mock, _calls) = install_fake_mobilecli(json!([]));
        let mut controller = Controller::default();
        controller.handle_message(r#"{"type":"tap","x":1,"y":2}"#);
        let posted = messages(&mock);
        let error = posted.iter().find(|m| m["type"] == "error").unwrap();
        assert_eq!(error["message"], "Choose a device first.");
        assert_eq!(error["unreachable"], false);
    }

    #[test]
    fn unreachable_server_reports_server_off() {
        let mock = MockHost::install().with_capabilities(&["net:localhost"]);
        mock.set_setting("serverUrl", r#""http://localhost:12000""#);
        mock.set_setting("autoStart", "false");
        mock.on_fetch(|_| Err(Error::Failed("error sending request: Connection refused".into())));
        let mut controller = Controller::default();
        controller.handle_message(r#"{"type":"devices"}"#);
        let posted = messages(&mock);
        assert!(posted.iter().any(|m| m["type"] == "server" && m["running"] == false), "{posted:?}");
        let error = posted.iter().find(|m| m["type"] == "error").unwrap();
        assert_eq!(error["unreachable"], true);
        assert!(error["message"].as_str().unwrap().contains("not reachable"));
    }

    #[test]
    fn declined_network_grant_explains_which_permission_is_missing() {
        let mock = MockHost::install().with_capabilities(&[]);
        mock.set_setting("serverUrl", r#""http://localhost:12000""#);
        mock.set_setting("autoStart", "false");
        let mut controller = Controller::default();
        controller.handle_message(r#"{"type":"devices"}"#);
        let posted = messages(&mock);
        let error = posted.iter().find(|m| m["type"] == "error").unwrap();
        assert_eq!(error["unreachable"], false);
        assert!(error["message"].as_str().unwrap().contains("Settings › Plugins"), "{error:?}");
    }

    #[test]
    fn devices_view_lists_all_devices_with_keys() {
        let devices = json!([
            {"id": "emulator-5554", "name": "Pixel 8", "platform": "android", "type": "emulator", "state": "online"},
            {"id": "ABCD-1234", "name": "iPhone 15", "platform": "ios", "type": "simulator", "state": "offline"}
        ]);
        let (mock, _calls) = install_fake_mobilecli(devices);
        let mut main = Main::default();
        let invocation = mock.invocation();
        let view = main.render(VIEW_DEVICES, None, &invocation).unwrap();
        let openidea_plugin::views::Body::List(items) = &view.body else {
            panic!("expected a list, got {:?}", view.body);
        };
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].key, "device:emulator-5554");
        assert_eq!(items[0].detail.as_deref(), Some("android · emulator · online"));
        assert_eq!(items[1].label, "iPhone 15");
    }

    #[test]
    fn devices_view_without_a_server_offers_start() {
        let mock = MockHost::install().with_capabilities(&["net:localhost"]);
        mock.set_setting("serverUrl", r#""http://localhost:12000""#);
        mock.on_fetch(|_| Err(Error::Failed("error sending request: Connection refused".into())));
        let mut main = Main::default();
        let invocation = mock.invocation();
        let view = main.render(VIEW_DEVICES, None, &invocation).unwrap();
        assert!(matches!(view.body, openidea_plugin::views::Body::Message(_)));
        assert!(view.toolbar.iter().any(|b| b.id == "start"));
        assert!(view.toolbar.iter().any(|b| b.id == "refresh"));
    }

    #[test]
    fn activating_a_device_selects_it_in_the_inspector() {
        let mock = MockHost::install().with_capabilities(&[]);
        let mut main = Main::default();
        let invocation = mock.invocation();
        main.handle(VIEW_DEVICES, ViewEvent::Activate("device:emulator-5554".into()), &invocation).unwrap();
        assert!(mock.revealed_views().contains(&VIEW_INSPECTOR.to_owned()), "{:?}", mock.revealed_views());
    }

    #[test]
    fn tab_messages_are_answered_in_the_same_tab() {
        let devices = json!([
            {"id": "emulator-5554", "name": "Pixel 8", "platform": "android", "type": "emulator", "state": "online"}
        ]);
        let (mock, _calls) = install_fake_mobilecli(devices);
        let mut main = Main::default();
        let invocation = mock.invocation();
        main.handle(TAB_ID, ViewEvent::from_tab_message(TAB_KEY, r#"{"type":"ready"}"#), &invocation).unwrap();

        let tab_msgs = mock.tab_messages();
        assert!(!tab_msgs.is_empty());
        assert!(tab_msgs.iter().all(|(tab, key, _)| tab == TAB_ID && key == TAB_KEY), "{tab_msgs:?}");
        let types: Vec<String> = tab_msgs
            .iter()
            .filter_map(|(_, _, text)| serde_json::from_str::<Value>(text).ok())
            .filter_map(|m| m["type"].as_str().map(str::to_owned))
            .collect();
        assert!(types.contains(&"screen".to_owned()), "{types:?}");
        assert!(mock.view_messages().is_empty(), "tab replies must not go to the tool-window view");
    }

    #[test]
    fn open_inspector_tab_command_opens_the_web_tab() {
        let mock = MockHost::install();
        let mut main = Main::default();
        main.run_command("open-inspector-tab", &mock.invocation(), None).unwrap();
        let key = (TAB_ID.to_owned(), TAB_KEY.to_owned());
        let tab = mock.web_tabs().get(&key).cloned().expect("the inspector tab was opened");
        assert_eq!(tab.title, "Mobile Inspector");
    }

    #[test]
    fn docs_command_opens_testfly_docs() {
        let mock = MockHost::install();
        let mut main = Main::default();
        let invocation = mock.invocation();
        main.run_command("docs", &invocation, None).unwrap();
        assert_eq!(mock.opened_urls(), vec![DOCS_URL.to_owned()]);
    }

    #[test]
    fn boot_without_a_device_key_is_invalid() {
        let mock = MockHost::install();
        let mut main = Main::default();
        let invocation = mock.invocation();
        assert!(matches!(main.run_command("boot-device", &invocation, None), Err(Error::Invalid(_))));
        assert!(matches!(main.run_command("nope", &invocation, None), Err(Error::NotFound(_))));
    }
}
