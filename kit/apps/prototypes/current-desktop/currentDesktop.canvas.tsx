// addon-features: terminal-engine
// The current desktop (T3125): the shell and the apps as they are on main, together and usable. Press an
// icon in the dock or a row in the launcher, drag a window by its title bar, open the Control Center by
// the clock. Every file, note, app and reading is made up.
import { entry } from "@rouge-kit/canvas";
import { library } from "../../../../apps/notes/src/notes.canvas.tsx";
import { CurrentDesktop } from "./currentDesktop.tsx";

//
// Entries.
//

export const Current = entry("Current desktop", () => <CurrentDesktop />, {
  group: "Desktop", size: [1440, 900], padding: 0, db: library("train"),
});
