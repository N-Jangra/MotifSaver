// Holds all input while the screensaver shows. An opaque cover with a live copy
// of the screensaver windows hides the desktop, so a crashed view leaves black.
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import St from 'gi://St';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const IFACE = `<node><interface name="org.motifsaver.Lock">
  <method name="Ready"><arg type="b" direction="out"/></method>
  <method name="Arm"><arg type="u" direction="in" name="after"/><arg type="b" direction="out"/></method>
  <method name="LockNow"><arg type="b" direction="out"/></method>
  <method name="Disarm"><arg type="b" direction="out"/></method>
  <signal name="Released"><arg type="s" name="why"/></signal>
</interface></node>`;

const JITTER = 10;              // pixels of pointer travel that are ignored
const SETTLE = 500;             // ms after arming in which motion is ignored
const RELEASE_WAIT = 1000;      // ms to wait for a key or button to be let go
const PROMPT_TIMEOUT = 30000;   // ms without input before the box hides
const CHECK_TIMEOUT = 15;       // s to wait for the password checker
// Only the system copy: a user-writable one could be swapped to read passwords.
const HELPER = '/usr/bin/motifsaver-auth';

const now = () => GLib.get_monotonic_time() / 1000;

export default class MotifSaverLock extends Extension {
    enable() {
        this._cover = null;
        this._bus = Gio.DBusExportedObject.wrapJSObject(IFACE, this);
        this._bus.export(Gio.DBus.session, '/org/motifsaver/Lock');
    }

    disable() {
        this._release('disabled');
        this._bus.unexport();
        this._bus = null;
    }

    // Without the password checker nobody could get out, so never arm then.
    Ready() {
        return GLib.file_test(HELPER, GLib.FileTest.IS_EXECUTABLE);
    }

    Arm(after) {
        if (this._cover)
            return true;
        if (!this.Ready())
            return false;

        const cover = new St.Widget({reactive: true, can_focus: true, style: 'background-color: black;'});
        cover.add_constraint(new Clutter.BindConstraint(
            {source: global.stage, coordinate: Clutter.BindCoordinate.ALL}));
        Main.uiGroup.add_child(cover);
        Main.uiGroup.set_child_above_sibling(cover, null);
        const grab = Main.pushModal(cover, {actionMode: Shell.ActionMode.NONE});
        // Another program holds a grab, so we could not keep input to ourselves.
        if (grab.is_revoked()) {
            Main.popModal(grab);
            cover.destroy();
            return false;
        }
        this._cover = cover;
        this._grab = grab;
        this._after = after * 1000;
        this._armed = now();
        this._forced = false;
        this._pressed = 0;
        this._anchor = null;
        this._prompt = null;
        this._clones = new Map();

        this._pictures = new Clutter.Actor();
        cover.add_child(this._pictures);
        this._events = cover.connect('captured-event', (_, event) => this._input(event));
        // Notifications and menus added later must not end up above the cover.
        this._raise = Main.uiGroup.connect('child-added',
            () => Main.uiGroup.set_child_above_sibling(cover, null));
        this._banners = Main.messageTray.bannerBlocked;
        Main.messageTray.bannerBlocked = true;
        global.stage.set_key_focus(cover);
        this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 200, () => {
            this._tick();
            return GLib.SOURCE_CONTINUE;
        });
        this._tick();
        return true;
    }

    // Ask for the password from now on, however short the screensaver has shown.
    LockNow() {
        if (!this._cover)
            return false;
        this._forced = true;
        return true;
    }

    // Lets go without a password, only while none is due yet.
    Disarm() {
        if (this._locked())
            return false;
        this._release('stopped');
        return true;
    }

    _locked() {
        return !!this._cover && (this._forced || now() - this._armed >= this._after);
    }

    _release(why) {
        if (!this._cover)
            return;
        this._stopCheck();
        GLib.source_remove(this._timer);
        this._cover.disconnect(this._events);
        Main.uiGroup.disconnect(this._raise);
        Main.messageTray.bannerBlocked = this._banners;
        Main.popModal(this._grab);
        this._cover.destroy();
        this._cover = this._grab = this._prompt = this._clones = this._pictures = null;
        this._bus.emit_signal('Released', new GLib.Variant('(s)', [why]));
    }

    _tick() {
        // Copy each screensaver window as it appears; they reopen when monitors change.
        const windows = global.get_window_actors()
            .filter(a => a.meta_window.get_wm_class() === 'motifsaver');
        for (const [actor, clone] of this._clones) {
            if (!windows.includes(actor)) {
                clone.destroy();
                this._clones.delete(actor);
            }
        }
        for (const actor of windows) {
            let clone = this._clones.get(actor);
            if (!clone) {
                clone = new Clutter.Clone({source: actor});
                this._pictures.add_child(clone);
                this._clones.set(actor, clone);
            }
            clone.set_position(actor.x, actor.y);
        }
        // GNOME keeps some releases, such as Super's, for itself.
        if (this._pressed && !this._locked() && now() - this._pressed > RELEASE_WAIT) {
            this._release('dismissed');
            return;
        }
        if (this._prompt && now() - this._typed > PROMPT_TIMEOUT && !this._checking)
            this._hidePrompt();
    }

    _input(event) {
        const type = event.type();
        const press = type === Clutter.EventType.KEY_PRESS ||
            type === Clutter.EventType.BUTTON_PRESS || type === Clutter.EventType.TOUCH_BEGIN;
        // Leaving on release, so the release does not reach the program underneath.
        const release = type === Clutter.EventType.KEY_RELEASE ||
            type === Clutter.EventType.BUTTON_RELEASE || type === Clutter.EventType.TOUCH_END;
        let moved = type === Clutter.EventType.SCROLL;
        if (type === Clutter.EventType.MOTION) {
            const [x, y] = event.get_coords();
            if (!this._anchor || now() - this._armed < SETTLE)
                this._anchor = [x, y];
            moved = Math.hypot(x - this._anchor[0], y - this._anchor[1]) > JITTER;
        }

        if (!this._locked()) {
            if (press)
                this._pressed ||= now();
            else if (moved || (release && this._pressed))
                this._release('dismissed');
            return Clutter.EVENT_STOP;
        }
        if (this._prompt) {
            this._typed = now();
            if (type === Clutter.EventType.KEY_PRESS && event.get_key_symbol() === Clutter.KEY_Escape) {
                this._hidePrompt();
                return Clutter.EVENT_STOP;
            }
            // The entry handles its own keys.
            return Clutter.EVENT_PROPAGATE;
        }
        if (press || moved)
            this._showPrompt(type === Clutter.EventType.KEY_PRESS ? event.get_key_unicode() : '');
        return Clutter.EVENT_STOP;
    }

    _showPrompt(first) {
        const box = new St.BoxLayout({
            orientation: Clutter.Orientation.VERTICAL,
            style: 'background-color: rgba(20,20,24,0.92); border-radius: 18px; padding: 28px; spacing: 14px;',
        });
        const title = new St.Label({
            text: GLib.get_real_name(),
            style: 'color: white; font-size: 18px; font-weight: bold; text-align: center;',
        });
        const entry = new St.PasswordEntry({hint_text: 'Password', can_focus: true, style: 'width: 320px;'});
        const note = new St.Label({text: ' ', style: 'color: #bbb; text-align: center;'});
        for (const child of [title, entry, note])
            box.add_child(child);
        this._cover.add_child(box);

        const monitor = Main.layoutManager.primaryMonitor;
        const [, width] = box.get_preferred_width(-1);
        const [, height] = box.get_preferred_height(width);
        box.set_position(Math.round(monitor.x + (monitor.width - width) / 2),
            Math.round(monitor.y + (monitor.height - height) / 2));

        this._prompt = box;
        this._entry = entry;
        this._note = note;
        this._checking = false;
        this._typed = now();
        entry.clutter_text.connect('activate', () => this._check());
        entry.grab_key_focus();
        // A printable first key starts the password rather than being lost.
        if (first && first >= ' ' && first !== '\u007f' && first !== ' ')
            entry.set_text(first);
    }

    _hidePrompt() {
        this._stopCheck();
        this._prompt.destroy();
        this._prompt = this._entry = this._note = null;
        this._checking = false;
        this._anchor = null;
        global.stage.set_key_focus(this._cover);
    }

    _check() {
        const password = this._entry.get_text();
        if (this._checking || !password)
            return;
        this._checking = true;
        this._note.text = 'Checking…';
        this._entry.clutter_text.editable = false;
        const prompt = this._prompt;
        const done = right => {
            // The box may be gone or replaced by the time the answer comes.
            if (this._prompt !== prompt)
                return;
            this._checking = false;
            if (right) {
                this._release('unlocked');
                return;
            }
            this._typed = now();
            this._note.text = 'That did not work. Try again.';
            this._entry.set_text('');
            this._entry.clutter_text.editable = true;
            this._entry.grab_key_focus();
        };
        try {
            const process = Gio.Subprocess.new([HELPER], Gio.SubprocessFlags.STDIN_PIPE);
            const run = {process, timer: 0};
            run.timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, CHECK_TIMEOUT, () => {
                run.timer = 0;
                process.force_exit();
                return GLib.SOURCE_REMOVE;
            });
            this._run = run;
            process.communicate_utf8_async(`${password}\n`, null, (source, result) => {
                if (run.timer)
                    GLib.source_remove(run.timer);
                run.timer = 0;
                if (this._run === run)
                    this._run = null;
                try {
                    source.communicate_utf8_finish(result);
                    done(source.get_successful());
                } catch (error) {
                    console.error(error);
                    done(false);
                }
            });
        } catch (error) {
            console.error(error);
            done(false);
        }
    }

    // Ends a password check that is still running.
    _stopCheck() {
        if (!this._run)
            return;
        if (this._run.timer)
            GLib.source_remove(this._run.timer);
        this._run.timer = 0;
        this._run.process.force_exit();
        this._run = null;
    }
}
