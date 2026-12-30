const LEFT = 1;

function note(down) {
  const word = down ? "pitterpat-down" : "pitterpat-up";
  const desktop = effects.desktops[0];
  if (desktop.objectName !== word)
    desktop.objectName = word;
}

if (effects.desktops) {
  effects.mouseChanged.connect((at, before, buttons) => note((buttons & LEFT) !== 0));
  note(false);
}
