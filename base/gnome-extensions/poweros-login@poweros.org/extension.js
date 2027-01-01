// powerOS shell tweaks (system extension).
// - fixes the clock time separator: gnome-desktop uses U+2236 RATIO when the
//   locale is UTF-8, which the installed fonts do not have (blank box).
// - shows '*' instead of the password circle for typed credentials in GDM.

import GLib from 'gi://GLib';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const STAR = 42; // '*'
const RATIO = '\u2236';
const SCAN_INTERVAL_MS = 200;

export default class PowerosLoginExtension extends Extension {
    enable() {
        this._connections = [];
        this._hooked = new WeakSet();
        this._clockLabel = null;
        this._clockId = 0;
        this._scanId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, SCAN_INTERVAL_MS, () => {
            this._fixClock();
            if (Main.sessionMode.isGreeter)
                this._scan(global.stage);
            return GLib.SOURCE_CONTINUE;
        });
        this._fixClock();
    }

    disable() {
        if (this._scanId) {
            GLib.source_remove(this._scanId);
            this._scanId = 0;
        }
        for (const [text, id] of this._connections)
            text.disconnect(id);
        this._connections = [];
        this._hooked = null;
        if (this._clockLabel && this._clockId)
            this._clockLabel.disconnect(this._clockId);
        this._clockLabel = null;
        this._clockId = 0;
    }

    _fixClock() {
        const label = Main.panel?.statusArea?.dateMenu?._clockDisplay;
        if (!label)
            return;
        if (this._clockLabel !== label) {
            if (this._clockLabel && this._clockId)
                this._clockLabel.disconnect(this._clockId);
            this._clockLabel = label;
            this._clockId = label.connect('notify::text', () => this._sanitizeClock(label));
        }
        this._sanitizeClock(label);
    }

    _sanitizeClock(label) {
        const text = label.text;
        if (!text || !text.includes(RATIO))
            return;
        const fixed = text.replaceAll(RATIO, ':');
        if (label.text !== fixed)
            label.text = fixed;
    }

    _scan(actor) {
        let child = actor.get_first_child();
        while (child) {
            if (child instanceof St.PasswordEntry)
                this._fixEntry(child);
            this._scan(child);
            child = child.get_next_sibling();
        }
    }

    _fixEntry(entry) {
        const text = entry.clutter_text;
        if (!text)
            return;

        if (!this._hooked.has(text)) {
            this._hooked.add(text);
            const id = text.connect('notify::password-char', () => {
                if (text.password_char !== STAR && text.password_char !== 0)
                    text.password_char = STAR;
            });
            this._connections.push([text, id]);
        }

        // 0 means the user chose to show the password text.
        if (text.password_char !== STAR && text.password_char !== 0)
            text.password_char = STAR;
    }
}
