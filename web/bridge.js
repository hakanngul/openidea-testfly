// OpenIDEA adapter for the TestFly Mobile Inspector page.
//
// Lets the unmodified TestFly Inspector webview scripts (inspector.js and selectors.js from
// testfly/extensions/vscode-mobile-inspector/media) run inside an OpenIDEA web view:
//   - page -> plugin messages travel as JSON text through openidea.postMessage;
//   - plugin -> page messages arrive through openidea.onMessage and are handed to the page's
//     window "message" listener with the matching origin, as VS Code's webview would;
//   - acquireVsCodeApi() is shimmed: postMessage, getState and setState.
//
// The page never talks to the network itself: the plugin's Rust code calls mobilecli over
// host::fetch and posts the answers back.
(function () {
    'use strict';
    const api = window.openidea;
    if (!api) return; // opened in a plain browser for a static preview: keep the page inert

    let savedState = null;
    let gotReply = false;
    let readyTimer = 0;
    const messageListeners = [];

    api.onMessage(text => {
        gotReply = true;
        if (readyTimer) {
            clearInterval(readyTimer);
            readyTimer = 0;
        }
        let data;
        try {
            data = JSON.parse(text);
        } catch (err) {
            return;
        }
        const event = { origin: window.location.origin, data };
        for (const listener of messageListeners) {
            try {
                listener(event);
            } catch (err) {
                console.error(err);
            }
        }
    });

    const realAddEventListener = window.addEventListener.bind(window);
    window.addEventListener = function (type, listener, options) {
        if (type === 'message' && typeof listener === 'function') {
            messageListeners.push(listener);
            return;
        }
        return realAddEventListener(type, listener, options);
    };

    window.acquireVsCodeApi = function () {
        return {
            postMessage(message) {
                try {
                    api.postMessage(JSON.stringify(message));
                } catch (err) {
                    console.error(err);
                }
                // The page asks for the device list once when it loads. Showing the view
                // activates the plugin, so that first message can arrive before the plugin
                // is listening: repeat it until the first answer arrives.
                if (message && message.type === 'ready' && !gotReply && !readyTimer) {
                    readyTimer = setInterval(() => {
                        if (gotReply) {
                            clearInterval(readyTimer);
                            readyTimer = 0;
                            return;
                        }
                        try {
                            api.postMessage(JSON.stringify(message));
                        } catch (err) {
                            // Ignore: the next tick tries again.
                        }
                    }, 700);
                }
            },
            getState() {
                return savedState;
            },
            setState(state) {
                savedState = state;
            },
        };
    };
})();
