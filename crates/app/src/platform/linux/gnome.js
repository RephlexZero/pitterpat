import Gio from "gi://Gio";
import GLib from "gi://GLib";

const NAME = "io.github.rephlexzero.Pitterpat";

export default class Pitterpat {
  enable() {
    this._last = "";
    this._owner = Gio.bus_watch_name(
      Gio.BusType.SESSION, NAME, Gio.BusNameWatcherFlags.NONE,
      () => this._start(), () => this._stop());
  }

  _start() {
    this._stop();
    this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 16, () => {
      const [x, y, mods] = global.get_pointer();
      const pressed = mods & 256 ? 1 : 0;
      const now = `${x},${y},${pressed},${global.stage.width},${global.stage.height}`;
      if (now !== this._last) {
        this._last = now;
        Gio.DBus.session.call(NAME, "/Pointer", NAME, "Moved",
          new GLib.Variant("(s)", [now]), null, Gio.DBusCallFlags.NO_AUTO_START, -1, null, null);
      }
      return GLib.SOURCE_CONTINUE;
    });
  }

  _stop() {
    if (this._timer)
      GLib.source_remove(this._timer);
    this._timer = 0;
    this._last = "";
  }

  disable() {
    this._stop();
    Gio.bus_unwatch_name(this._owner);
  }
}
