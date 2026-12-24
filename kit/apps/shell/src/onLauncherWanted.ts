// When the launcher's part comes back after its errors left it out: its key was pressed, and the
// compositor found no panel to show (T972). In a file of its own as the check's program has the part
// too (test/app/faults.tsx).
import { watchLauncher } from "@rouge-kit/shell-feed";

export const onLauncherWanted = (comeBack: () => void): (() => void) =>
  watchLauncher(event => {
    if (event === "wanted") {
      comeBack();
    }
  }).stop;
