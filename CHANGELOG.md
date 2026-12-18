# Changelog

## 0.1.3

- JSON-RPC errors from a dead Android adb daemon ("ADB server didn't ACK", "failed to start daemon", "cannot connect to daemon") are cut to their first paragraph and get an actionable hint: run `ADB_MDNS=0 adb start-server` (the adb 37.x server aborts on macOS in its mDNS zero-config thread; the `libusb`/`stepWithCompactEncoding` lines are its backtrace).
- A mobilecli server started by the plugin now gets `ADB_MDNS=0` in its environment, so the adb server it starts stays alive (an `ADB_MDNS` already set in the environment is left alone).
- README troubleshooting section for the Android adb daemon error.

## 0.1.2

- Open the same inspector page as a wide editor tab: **TestFly: Open Mobile Inspector in Editor Tab** (declared web tab `inspector-tab`, key `main`); messages from the tab are answered to that tab, so the side tool window and the editor tab can be open at the same time.
- Fit a narrow side tool window (300–360 px): the toolbar, pane headers and finder wrap instead of overflowing, the device picker shrinks to the panel width and the platform badge hides when the device name already shows it.

## 0.1.1

- Fix the TestFly Inspector and Devices tool-window icons: the SVG attributes moved onto an inner group so the IDE's icon renderer draws them (the 0.1.0 icons had `stroke`/`fill` on the root `<svg>`, which the renderer drops, leaving blank buttons).
- Icon files renamed to `icons/testfly-inspector.svg` and `icons/testfly-devices.svg` so running IDEs re-fetch them on plugin reload.

## 0.1.0

- **TestFly Inspector** tool-window web view: device screenshot, UI tree with mobilecli `@eN` refs, Snapshot and Record tabs, element attributes, ranked TestFly selectors and `@MobileFind` page-object fields, Appium-style finder with match navigation, Inspect/Tap/Record modes, device controls (Back, Home, swipes, type), Live refresh and Bounds overlay, server start/stop.
- **Devices** view: every online and offline device mobilecli knows, open in the Inspector, right-click **Boot Device** / **Shut Down Device**, Refresh and Start Server.
- Settings: `serverUrl`, `autoStart`, `autoRefreshAfterAction`.
- File templates: TestNG, JUnit 5, Cucumber runner, Cucumber steps, API test, mobile page object, mobile test, `testfly.yml`.
- Java snippets for TestFly web, AI, mobile and API APIs.
- Agent skill `testfly` teaching TestFly to the IDE's coding agents.
- Run targets: **TestFly tests (Maven)** and **TestFly tests (Gradle)** when `testfly.yml` is present.
