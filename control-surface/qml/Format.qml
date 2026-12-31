pragma Singleton
import QtQuick

QtObject {
    function dB(v) {
        return (v > 0 ? "+" : "") + v.toFixed(1) + " dB";
    }

    function pct(v) {
        return Math.round(v * 100) + "%";
    }
}
