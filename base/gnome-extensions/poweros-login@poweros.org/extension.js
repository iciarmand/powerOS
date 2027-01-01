// powerOS login screen tweaks.
// Run only in the GDM greeter (session-modes: ["gdm"]).
// - hides the clock in the top bar
// - shows '*' instead of the password circle for typed credentials

import GLib from 'gi://GLib';
import St from 'gi://St';

import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const STAR = 42; // '*'
const SCAN_INTERVAL_MS = 200;

export default class PowerosLoginExtension extends Extension {
    enable() {
        this._connections = [];
        this._hooked = new WeakSet();
        this._hideClock();
        this._scanId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, SCAN_INTERVAL_MS, () => {
            this._scan(global.stage);
            this._hideClock();
            return GLib.SOURCE_CONTINUE;
        });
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
        const dateMenu = Main.panel?.statusArea?.dateMenu;
        dateMenu?.container?.show();
    }

    _hideClock() {
        const dateMenu = Main.panel?.statusArea?.dateMenu;
        if (dateMenu?.container && dateMenu.container.visible)
            dateMenu.container.hide();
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
