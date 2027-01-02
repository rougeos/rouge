import { serveFileRequests, serveShowRequests } from "@rouge-kit/apps";
import { Button, EmptyState, WindowFrame } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { onClosing, onLaunch, quit, render, Window } from "@rouge-kit/react";
import { desktopPeer } from "@rouge-kit/react/socket-peer";
import { keepInDock } from "@rouge-kit/system/dock-folders";
import { disks } from "@rouge-kit/system/disks";
import { filesFolder } from "../../accountFolders.ts";
import { NoRoomForFilesBackup, openFilesDb } from "./openFilesDb.ts";
import { noAnswer } from "./showItem.ts";
import { thumbnailStore } from "./thumbnailStore.ts";
import { startFiles } from "./startFiles.tsx";
import { reportTrash } from "./trashReport.ts";
import { NewerFilesDatabase } from "./writeFilesDb.ts";

// The focused canvas never loads this entry point. A development launch on a Mac
// must not default to browsing the signed-in person's files.
if (process.platform !== "linux") {
  throw new Error("Use the Files canvas entry on this platform.");
}

// The launcher can also start Files without a window to warm its folder.
try {
  await startFiles(
    filesFolder(), await openFilesDb(), undefined, undefined, serveShowRequests, thumbnailStore(), serveFileRequests, disks, keepInDock,
    trash => reportTrash(trash, desktopPeer),
  );
} catch (error) {
  const needsSpace = error instanceof NoRoomForFilesBackup;
  if (!needsSpace && !(error instanceof NewerFilesDatabase)) throw error;

  // Warmup stays silent. A visible launch gets one explanation without claiming
  // a saved window or starting any transfers. Quit lets the next start try again.
  const stopShowing = serveShowRequests(async () => noAnswer);
  render(null);
  const stopLaunches = onLaunch(launch => {
    render(
      <Window isRestorable={false} onClose={quit}>
        <WindowFrame title={t`Files`} isAppWindow>
          <EmptyState
            title={needsSpace ? t`Not Enough Disk Space` : t`Files Needs an Update`}
            description={needsSpace
              ? t`Free up space, then reopen Files so it can back up your saved windows and transfer history.`
              : t`Update Files to read the windows and transfer history saved by a newer version.`}
            testID="files-startup"
          >
            <Button testID="files-startup-quit" onPress={quit}><Tr>Quit</Tr></Button>
          </EmptyState>
        </WindowFrame>
      </Window>,
    );
    if (launch.kind === "open" || launch.kind === "restore") return false;
  });
  onClosing(() => {
    stopLaunches();
    stopShowing();
  });
}
