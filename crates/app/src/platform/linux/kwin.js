function tell() {
  const p = workspace.cursorPos;
  callDBus("io.github.rephlexzero.Pitterpat", "/Pointer", "io.github.rephlexzero.Pitterpat", "Moved", `${p.x},${p.y}`);
}
workspace.cursorPosChanged.connect(tell);
tell();
