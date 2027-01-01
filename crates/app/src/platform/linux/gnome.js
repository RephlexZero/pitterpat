import Clutter from "gi://Clutter";
import Gio from "gi://Gio";
import GLib from "gi://GLib";
import {InjectionManager} from "resource:///org/gnome/shell/extensions/extension.js";
import {PopupBaseMenuItem} from "resource:///org/gnome/shell/ui/popupMenu.js";

const NAME = "io.github.rephlexzero.Pitterpat";
const TRAY = "pitterpat";

function staysOpenAfter(item) {
  const menu = item._getTopMenu();
  if (menu.sourceActor?._indicator?.id !== TRAY)
    return false;
  const isInSubmenu = item._parent !== menu;
  return isInSubmenu || item._dbusItem?.propertyGet("toggle-type") === "checkmark";
}

function activateAndStayOpen(activate) {
  return function (event) {
    if (!staysOpenAfter(this)) {
      activate.call(this, event);
      return;
    }
    const menu = this._getTopMenu();
    menu.close = () => {};
    try {
      activate.call(this, event);
    } finally {
      delete menu.close;
    }
  };
}

export default class Pitterpat {
  enable() {
    this._changes = new InjectionManager();
    this._changes.overrideMethod(PopupBaseMenuItem.prototype, "activate", activateAndStayOpen);
    this._last = "";
    this._owner = Gio.bus_watch_name(
      Gio.BusType.SESSION, NAME, Gio.BusNameWatcherFlags.NONE,
      () => this._start(), () => this._stop());
  }

  _tell(what, words) {
    Gio.DBus.session.call(NAME, "/Pointer", NAME, what,
      new GLib.Variant("(s)", [words]), null, Gio.DBusCallFlags.NO_AUTO_START, -1, null, null);
  }

  _look() {
    const display = global.display;
    const middles = [];
    for (let i = 0; i < display.get_n_monitors(); i++) {
      if (display.get_monitor_in_fullscreen(i)) {
        const r = display.get_monitor_geometry(i);
        middles.push(`${r.x + r.width / 2},${r.y + r.height / 2}`);
      }
    }
    this._tell("Covered", middles.join(";"));
  }

  _start() {
    this._stop();
    this._full = global.display.connect("in-fullscreen-changed", () => this._look());
    this._look();
    this._turned = 0;
    this._tell("Turned", "0");
    this._wheel = global.stage.connect("captured-event", (_stage, event) => {
      if (event.type() === Clutter.EventType.SCROLL && event.get_scroll_direction() === Clutter.ScrollDirection.SMOOTH)
        this._turned += event.get_scroll_delta()[1];
      return Clutter.EVENT_PROPAGATE;
    });
    this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 16, () => {
      const [x, y, mods] = global.get_pointer();
      const pressed = mods & 256 ? 1 : 0;
      const now = `${x},${y},${pressed},${global.stage.width},${global.stage.height}`;
      if (now !== this._last) {
        this._last = now;
        this._tell("Moved", now);
      }
      if (this._turned !== 0) {
        this._tell("Turned", `${this._turned}`);
        this._turned = 0;
      }
      return GLib.SOURCE_CONTINUE;
    });
  }

  _stop() {
    if (this._timer)
      GLib.source_remove(this._timer);
    if (this._full)
      global.display.disconnect(this._full);
    if (this._wheel)
      global.stage.disconnect(this._wheel);
    this._wheel = 0;
    this._timer = 0;
    this._full = 0;
    this._last = "";
  }

  disable() {
    this._changes.clear();
    this._stop();
    Gio.bus_unwatch_name(this._owner);
  }
}
