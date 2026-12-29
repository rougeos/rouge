// The installer's program (T2445): what the stick shows, over the installer's service.
import { render } from "@rouge-kit/react";
import { InstallerWindow } from "./installerWindow.tsx";

// The setup of an installed computer is another program. Where the unit does not say that this is the
// stick, nothing is drawn: these pages erase disks.
if (process.env.ROUGE_SETUP !== "stick") {
  console.error("[installer] not started from the installer's stick (ROUGE_SETUP): it ends");
  process.exit(1);
}
render(<InstallerWindow />);
