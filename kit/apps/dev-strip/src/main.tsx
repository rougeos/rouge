// The development strip (T299), for the dev/TEST image only: a strip at the bottom of the screen
// with one plain button per app of the play set, each opening another window of that app, since
// the desktop has no launcher or dock yet. It is a piece of the shell, started by the compositor
// from /usr/share/rouge/shell.d/dev-strip.shell. Not a design: a row of the library's buttons.
import { render } from "@rouge-kit/react";
import { DevStrip } from "./devStrip.tsx";

render(<DevStrip />);
