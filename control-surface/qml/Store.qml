pragma Singleton
import QtQuick
import com.pulse3d.backend

// The interface's only link to the Rust service.
QtObject {
    id: store

    readonly property var snapshot: Backend.snapshot ? JSON.parse(Backend.snapshot) : null
    readonly property var settings: snapshot ? snapshot.settings : null
    readonly property bool windows: snapshot ? snapshot.os === "windows" : false

    property string error: ""
    property var devices: ({ outputs: [], inputs: [] })
    property var mixerApps: []
    property bool mixerLoaded: false
    property string mixerError: ""
    property string report: ""
    property string importMessage: ""
    property var pending: ({})

    // Quiet request: `done(ok, value)` handles the outcome, errors included.
    function call(method, params, done) {
        const id = Backend.call(method, JSON.stringify(params || {}));
        if (done)
            pending[id] = done;
    }

    // Something the person asked for: failures show in the banner.
    function run(method, params, done) {
        call(method, params, (ok, value) => {
            store.error = ok ? "" : value;
            if (ok && done)
                done(value);
        });
    }

    function act(action) {
        run("act", { action: action });
    }

    function refresh() {
        call("snapshot");
    }

    // The three groups below are patched in place first, so quick successive edits
    // build on each other instead of on the last snapshot.
    function patchParams(change) {
        act({ type: "params", params: Object.assign(settings.params, change) });
    }

    function patchMic(change) {
        act({ type: "mic", params: Object.assign(settings.mic, change) });
    }

    function patchRouting(change) {
        act({ type: "routing", routing: Object.assign(settings.routing, change) });
    }

    function setPrefs(change) {
        const s = settings;
        act(Object.assign({
            type: "prefs",
            mixerOn: s.mixerOn,
            balance: s.balance,
            autoSwitch: s.autoSwitch,
            accent: s.accent,
            closeToTray: s.closeToTray,
            shortcuts: s.shortcuts,
            batteryAlert: s.batteryAlert
        }, change));
    }

    function setButtons(change) {
        const s = settings;
        act(Object.assign({
            type: "buttons",
            chat: s.buttonChat,
            game: s.buttonGame,
            swap: s.swapButtons
        }, change));
    }

    function scanDevices() {
        run("devices", {}, value => store.devices = value);
    }

    function loadMixer() {
        call("mixer_apps", {}, (ok, value) => {
            store.mixerError = ok ? "" : value;
            if (ok) {
                store.mixerApps = value;
                store.mixerLoaded = true;
            }
        });
    }

    // Show a mixer change at once; the next poll confirms it.
    function setApp(exe, key, value, type) {
        mixerApps = mixerApps.map(a => a.exe === exe ? Object.assign({}, a, { [key]: value }) : a);
        act({ type: type, exe: exe, [key]: value });
    }

    property Connections link: Connections {
        target: Backend

        function onReplied(id, ok, payload) {
            const done = store.pending[id];
            if (!done)
                return;
            delete store.pending[id];
            done(ok, ok ? JSON.parse(payload) : payload);
        }
    }
}
