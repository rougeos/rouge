// The menu bar over an app in full screen, to try (T1639): the owner, 2026-12-26, "on mac even
// fullscreen apps still show the menu bar on auto-hide when the cursor is all the way to the top".
import { entry } from "@rouge-kit/canvas";
import { FullScreenStage } from "./fullScreenStage.tsx";

//
// Entries.
//

export const TryIt = entry("Menu bar over full screen (try it)", () => <FullScreenStage />, {
  group: "Prototypes/Desktop",
  padding: 0,
  center: false,
  background: "sunken",
});
