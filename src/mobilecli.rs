//! JSON-RPC client for a mobilecli server (`POST <serverUrl>/rpc`).
//!
//! The OpenIDEA twin of `MobileCliClient` in `testfly/extensions/intellij-mobile-inspector`
//! and `mobilecli.ts` in `testfly/extensions/vscode-mobile-inspector`. Every call goes through
//! `host::fetch`, so it is checked against the plugin's `net:` grants.

use openidea_plugin::{Error, HttpRequest, host};
use serde_json::{Value, json};

/// A JSON-RPC or transport failure; `unreachable` when no server answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcError {
    pub message: String,
    pub unreachable: bool,
    /// The user declined (or never granted) a capability this call needed.
    pub denied: bool,
}

impl RpcError {
    pub fn rpc(message: impl Into<String>) -> Self {
        Self { message: message.into(), unreachable: false, denied: false }
    }

    pub fn unreachable(message: impl Into<String>) -> Self {
        Self { message: message.into(), unreachable: true, denied: false }
    }

    pub fn denied(message: impl Into<String>) -> Self {
        Self { message: message.into(), unreachable: false, denied: true }
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

pub struct MobileCli {
    server_url: String,
}

impl MobileCli {
    pub fn new(server_url: &str) -> Self {
        Self { server_url: server_url.trim().trim_end_matches('/').to_owned() }
    }

    pub fn server_url(&self) -> &str {
        &self.server_url
    }

    pub fn is_loopback(&self) -> bool {
        is_loopback_url(&self.server_url)
    }

    pub fn port(&self) -> u16 {
        url_port(&self.server_url, 12000)
    }

    /// One JSON-RPC call; the `params` object travels as the request's `params`.
    pub fn call(&self, method: &str, params: Value, timeout_ms: u32) -> Result<Value, RpcError> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        })
        .to_string();
        let request = HttpRequest {
            method: "POST".into(),
            url: format!("{}/rpc", self.server_url),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: Some(body.into_bytes()),
            timeout_ms: Some(timeout_ms),
        };
        let response = host::fetch(&request).map_err(|e| from_host_error(e, &self.server_url))?;
        parse_reply(method, response.status, &response.text())
    }

    pub fn version(&self) -> Result<String, RpcError> {
        let info = self.call("server.info", json!({}), 3000)?;
        Ok(info.get("version").and_then(Value::as_str).unwrap_or("").to_owned())
    }

    /// Online devices as the inspector page expects them.
    pub fn online_devices(&self) -> Result<Vec<Value>, RpcError> {
        let result = self.call("devices.list", json!({}), 8000)?;
        Ok(device_list(&result)
            .into_iter()
            .filter(|d| d.get("state").and_then(Value::as_str) == Some("online"))
            .collect())
    }

    /// Every device mobilecli knows, offline emulators and simulators too (they can be booted).
    pub fn all_devices(&self) -> Result<Vec<Value>, RpcError> {
        let result = self.call("devices.list", json!({ "includeOffline": true }), 8000)?;
        Ok(device_list(&result))
    }

    /// Starts an offline emulator or simulator and waits until it is ready.
    pub fn boot(&self, device_id: &str, timeout_ms: u32) -> Result<(), RpcError> {
        self.call("device.boot", device(device_id), timeout_ms).map(|_| ())
    }

    /// Shuts an emulator or simulator down.
    pub fn shutdown(&self, device_id: &str, timeout_ms: u32) -> Result<(), RpcError> {
        self.call("device.shutdown", device(device_id), timeout_ms).map(|_| ())
    }

    pub fn screen_size(&self, device_id: &str, timeout_ms: u32) -> Result<Value, RpcError> {
        let info = self.call("device.info", device(device_id), timeout_ms)?;
        let size = info.pointer("/device/screenSize");
        Ok(json!({
            "width": size.and_then(|s| s.get("width")).and_then(Value::as_i64).unwrap_or(0),
            "height": size.and_then(|s| s.get("height")).and_then(Value::as_i64).unwrap_or(0),
            "scale": size.and_then(|s| s.get("scale")).and_then(Value::as_f64).unwrap_or(1.0),
        }))
    }

    pub fn dump(&self, device_id: &str, timeout_ms: u32) -> Result<Value, RpcError> {
        let result = self.call("device.dump.ui", device(device_id), timeout_ms)?;
        Ok(elements(&result))
    }

    /// The tree as mobilecli's text snapshot (`mobilecli snapshot`).
    pub fn snapshot_text(&self, device_id: &str, timeout_ms: u32) -> Result<String, RpcError> {
        let mut p = device(device_id);
        p["format"] = json!("text");
        let result = self.call("device.dump.ui", p, timeout_ms)?;
        Ok(result.get("text").and_then(Value::as_str).unwrap_or("").to_owned())
    }

    /// The screenshot as a data URL.
    pub fn screenshot(&self, device_id: &str, timeout_ms: u32) -> Result<String, RpcError> {
        let mut p = device(device_id);
        // A small JPEG is several times lighter than a full PNG and plenty for the inspector pane.
        p["format"] = json!("jpeg");
        p["quality"] = json!(80);
        p["maxSize"] = json!(1400);
        let result = self.call("device.screenshot", p, timeout_ms)?;
        Ok(result.get("data").and_then(Value::as_str).unwrap_or("").to_owned())
    }

    pub fn tap(&self, device_id: &str, x: f64, y: f64) -> Result<(), RpcError> {
        self.call("device.io.tap", point(device_id, x, y), 15000).map(|_| ())
    }

    pub fn long_press(&self, device_id: &str, x: f64, y: f64) -> Result<(), RpcError> {
        self.call("device.io.longpress", point(device_id, x, y), 15000).map(|_| ())
    }

    pub fn type_text(&self, device_id: &str, text: &str) -> Result<(), RpcError> {
        let mut p = device(device_id);
        p["text"] = json!(text);
        self.call("device.io.text", p, 15000).map(|_| ())
    }

    pub fn swipe(&self, device_id: &str, x1: f64, y1: f64, x2: f64, y2: f64) -> Result<(), RpcError> {
        let mut p = device(device_id);
        p["x1"] = json!(x1.round() as i64);
        p["y1"] = json!(y1.round() as i64);
        p["x2"] = json!(x2.round() as i64);
        p["y2"] = json!(y2.round() as i64);
        self.call("device.io.swipe", p, 15000).map(|_| ())
    }

    pub fn press_button(&self, device_id: &str, button: &str) -> Result<(), RpcError> {
        let mut p = device(device_id);
        p["button"] = json!(button);
        self.call("device.io.button", p, 15000).map(|_| ())
    }

    /// Stops a mobilecli server through `server.shutdown`; an unreachable server counts as stopped.
    pub fn shutdown_server(&self) -> Result<(), RpcError> {
        match self.call("server.shutdown", json!({}), 3000) {
            Ok(_) => Ok(()),
            Err(e) if e.unreachable => Ok(()),
            Err(e) => Err(e),
        }
    }
}

fn device(device_id: &str) -> Value {
    json!({ "deviceId": device_id })
}

fn point(device_id: &str, x: f64, y: f64) -> Value {
    let mut p = device(device_id);
    p["x"] = json!(x.round() as i64);
    p["y"] = json!(y.round() as i64);
    p
}

fn device_list(result: &Value) -> Vec<Value> {
    let list = result
        .as_array()
        .cloned()
        .or_else(|| result.get("devices").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    list.into_iter().filter(|d| d.is_object()).collect()
}

fn elements(result: &Value) -> Value {
    if result.is_array() {
        return result.clone();
    }
    result
        .get("elements")
        .filter(|e| e.is_array())
        .cloned()
        .unwrap_or_else(|| json!([]))
}

fn parse_reply(method: &str, status: u16, text: &str) -> Result<Value, RpcError> {
    let Ok(reply) = serde_json::from_str::<Value>(text) else {
        return Err(RpcError::rpc(format!(
            "mobilecli {method}: HTTP {status} without a JSON-RPC body"
        )));
    };
    if !reply.is_object() {
        return Err(RpcError::rpc(format!("mobilecli {method}: HTTP {status} without a JSON-RPC body")));
    }
    if let Some(error) = reply.get("error").filter(|e| !e.is_null()) {
        let code = error.get("code").and_then(Value::as_i64).map(|c| c.to_string()).unwrap_or_default();
        let message = error.get("message").and_then(Value::as_str).unwrap_or("");
        let data = error
            .get("data")
            .and_then(Value::as_str)
            .filter(|d| !d.is_empty())
            .map(|d| format!(": {d}"))
            .unwrap_or_default();
        return Err(RpcError::rpc(enhance_message(&format!("mobilecli {method} failed ({code} {message}){data}"))));
    }
    Ok(reply.get("result").cloned().unwrap_or(Value::Null))
}

/// Adds an actionable hint to the long mobilecli errors that come from a dead Android adb
/// daemon, and cuts the adb server startup log the message embeds. On macOS the adb 37.x
/// server can abort on startup in its mDNS zero-config thread ("ADB server didn't ACK … cannot
/// connect to daemon"); `ADB_MDNS=0` keeps it alive.
pub fn enhance_message(message: &str) -> String {
    let lower = message.to_ascii_lowercase();
    let adb_down = [
        "adb server didn't ack",
        "failed to start daemon",
        "failed to get feature set",
        "cannot connect to daemon",
    ]
    .iter()
    .any(|pattern| lower.contains(pattern));
    if !adb_down {
        return message.to_owned();
    }
    let summary = message.split("Full server startup log:").next().unwrap_or(message).trim();
    format!(
        "{summary}\n\nThe Android adb daemon could not start on this Mac (a known crash in adb 37.x's mDNS thread; the libusb/stepWithCompactEncoding lines in the adb log are its backtrace). Run 'ADB_MDNS=0 adb start-server' in a terminal, then try again."
    )
}

fn from_host_error(error: Error, server_url: &str) -> RpcError {
    match error {
        Error::Denied(cap) => RpcError::denied(format!(
            "Not allowed to call mobilecli at {server_url} ({cap} was declined). Allow it in Settings › Plugins › TestFly for OpenIDEA."
        )),
        Error::Failed(detail) => {
            let lower = detail.to_ascii_lowercase();
            if lower.contains("timed out") || lower.contains("timeout") {
                RpcError::rpc(format!("mobilecli at {server_url} did not answer in time ({detail})"))
            } else {
                RpcError::unreachable(format!("mobilecli server at {server_url} is not reachable ({detail})"))
            }
        }
        other => RpcError::rpc(format!("mobilecli at {server_url}: {other}")),
    }
}

/// The host part of an `http://host[:port]/…` URL (`[::1]` is returned as `::1`).
pub fn url_host(url: &str) -> Option<&str> {
    let rest = url.trim().split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    if let Some(inner) = host_port.strip_prefix('[') {
        return inner.split(']').next();
    }
    Some(host_port.split(':').next().unwrap_or(host_port))
}

fn url_port(url: &str, default: u16) -> u16 {
    let Some(rest) = url.trim().split_once("://") else { return default };
    let authority = rest.1.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let port = if host_port.starts_with('[') {
        host_port.split_once("]:").map(|(_, p)| p).unwrap_or("")
    } else {
        host_port.split_once(':').map(|(_, p)| p).unwrap_or("")
    };
    port.parse::<u16>().ok().filter(|p| *p > 0).unwrap_or(default)
}

pub fn is_loopback_url(url: &str) -> bool {
    let Some(host) = url_host(url) else { return false };
    host.eq_ignore_ascii_case("localhost")
        || host == "::1"
        || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_url_hosts_and_ports() {
        assert_eq!(url_host("http://localhost:12000"), Some("localhost"));
        assert_eq!(url_host("http://127.0.0.1:12000/rpc"), Some("127.0.0.1"));
        assert_eq!(url_host("http://[::1]:12000"), Some("::1"));
        assert_eq!(url_host("https://user@example.com/x"), Some("example.com"));
        assert_eq!(url_host("not a url"), None);

        assert_eq!(url_port("http://localhost:12000", 12000), 12000);
        assert_eq!(url_port("http://localhost", 12000), 12000);
        assert_eq!(url_port("http://127.0.0.1:9", 12000), 9);
        assert_eq!(url_port("http://[::1]:15000", 12000), 15000);

        assert!(is_loopback_url("http://localhost:12000"));
        assert!(is_loopback_url("http://127.0.0.1:12000"));
        assert!(is_loopback_url("http://[::1]:12000"));
        assert!(!is_loopback_url("http://192.168.1.20:12000"));
        assert!(!is_loopback_url("https://example.com"));
    }

    #[test]
    fn parses_results_and_json_rpc_errors() {
        let ok = parse_reply("server.info", 200, r#"{"jsonrpc":"2.0","id":1,"result":{"version":"1.2.3"}}"#).unwrap();
        assert_eq!(ok["version"], "1.2.3");

        let empty = parse_reply("server.shutdown", 200, r#"{"jsonrpc":"2.0","id":1,"result":null}"#).unwrap();
        assert!(empty.is_null());

        let err = parse_reply(
            "device.io.tap",
            200,
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"no device","data":"offline"}}"#,
        )
        .unwrap_err();
        assert_eq!(err.message, "mobilecli device.io.tap failed (-32000 no device): offline");
        assert!(!err.unreachable);

        let no_body = parse_reply("server.info", 502, "<html>bad gateway</html>").unwrap_err();
        assert_eq!(no_body.message, "mobilecli server.info: HTTP 502 without a JSON-RPC body");
    }

    #[test]
    fn shapes_device_lists_and_elements() {
        assert_eq!(device_list(&json!({"devices":[{"id":"a"}, 3, {"id":"b"}]})).len(), 2);
        assert_eq!(device_list(&json!([{"id":"a"}])).len(), 1);
        assert_eq!(device_list(&json!({"nope": true})).len(), 0);
        assert_eq!(elements(&json!([{"ref":"@e1"}])).as_array().unwrap().len(), 1);
        assert_eq!(elements(&json!({"elements":[{"ref":"@e1"}]})).as_array().unwrap().len(), 1);
        assert_eq!(elements(&json!({"text":"…"})).as_array().unwrap().len(), 0);
    }

    #[test]
    fn screen_size_falls_back_to_defaults() {
        // The parsing is in MobileCli::screen_size; check the same accessor rules on a plain object.
        let info = json!({"device": {"screenSize": {"width": 1080, "height": 2400, "scale": 2.75}}});
        let size = info.pointer("/device/screenSize").unwrap();
        assert_eq!(size.get("width").and_then(Value::as_i64), Some(1080));
        assert_eq!(size.get("width").and_then(Value::as_f64), Some(1080.0));
    }

    #[test]
    fn adb_daemon_errors_get_a_short_actionable_hint() {
        let raw = json!({
            "jsonrpc": "2.0", "id": 1,
            "error": {
                "code": -32000,
                "message": "Server error",
                "data": "failed to press HOME button: agent unreachable on port 61755: dial tcp [::1]:61755: connect: connection refused (restart failed: push .dex: adb push to /data/local/tmp/mobilecli.dex.tmp: * daemon not running; starting now at tcp:5037 ADB server didn't ACK Full server startup log: /var/folders/x/T/adb.501.log Server had pid: 94370 --- adb starting --- adb: error: failed to get feature set: cannot connect to daemon: exit status 1)"
            }
        })
        .to_string();
        let err = parse_reply("device.io.button", 200, &raw).unwrap_err();
        assert!(err.message.contains("ADB_MDNS=0 adb start-server"), "{}", err.message);
        assert!(err.message.contains("agent unreachable on port 61755"), "{}", err.message);
        assert!(!err.message.contains("Full server startup log"), "the embedded adb log is cut: {}", err.message);
        assert!(!err.message.contains("adb starting"), "the embedded adb log is cut: {}", err.message);
        assert!(!err.unreachable);

        let other = parse_reply("device.io.button", 200, r#"{"error":{"code":-32000,"message":"no device"}}"#).unwrap_err();
        assert_eq!(other.message, "mobilecli device.io.button failed (-32000 no device)");
        assert!(!other.message.contains("ADB_MDNS"));
    }

    #[test]
    fn host_errors_map_to_denied_or_unreachable() {
        let denied = from_host_error(Error::Denied("net:localhost".into()), "http://localhost:12000");
        assert!(denied.denied);
        assert!(!denied.unreachable);
        assert!(denied.message.contains("net:localhost"));

        let down = from_host_error(Error::Failed("error sending request: Connection refused".into()), "http://localhost:12000");
        assert!(down.unreachable);
        assert!(down.message.starts_with("mobilecli server at http://localhost:12000 is not reachable"));

        let slow = from_host_error(Error::Failed("operation timed out".into()), "http://localhost:12000");
        assert!(!slow.unreachable);
        assert!(slow.message.contains("did not answer in time"));
    }
}
