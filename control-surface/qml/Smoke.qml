import QtQml
import com.pulse3d.backend

// Automation only: with P3D_UI_SMOKE=<folder>, picture every page and the banner, then quit.
QtObject {
    id: smoke

    property var window
    property var overlay
    property var surface
    readonly property string folder: Backend.smokeDir()
    property int step: 0

    function picture(item, name) {
        item.grabToImage(result => {
            result.saveToFile(smoke.folder + "/" + name + ".png");
            smoke.step += 1;
            clock.restart();
        });
    }

    function advance() {
        const count = window.pages.length;
        if (step < count) {
            if (window.page !== step) {
                window.page = step;
                clock.restart();
                return;
            }
            picture(surface, step.toString().padStart(2, "0") + "-" + window.pages[step].name);
        } else if (step === count) {
            if (!overlay.visible) {
                overlay.flash("HEADSET", "Connected");
                clock.restart();
                return;
            }
            picture(overlay.content, count.toString().padStart(2, "0") + "-Overlay");
        } else {
            Qt.quit();
        }
    }

    property Timer clock: Timer {
        interval: 600
        running: smoke.folder !== ""
        onTriggered: smoke.advance()
    }
}
