import { Text, WindowFrame } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { setDb } from "@rouge-kit/live-query";
import { bringForward, render, setUnfinishedWork, Window } from "@rouge-kit/react";
import { openNotesDb } from "./library.ts";
import { Notes } from "./notes.tsx";
import { trackDrafts } from "./useNotes.ts";

// Design previews open only the canvas's disposable database.
if (process.platform !== "linux") {
  throw new Error("Use the Notes canvas entry on this platform.");
}

const db = await openNotesDb().catch(() => undefined);
if (db && !("reason" in db)) {
  setDb(db);
  // Closing the sole window and choosing Quit both ask about unfinished
  // work. Keep the editor and its recovery controls in front. After recovery
  // the person can close again, without an automatic retry or quit.
  const report = trackDrafts(setUnfinishedWork, question => {
    if (question) {
      bringForward("notes");
      question.cancel();
    }
  });
  render(
    <Window id="notes" onClose={() => {}}>
      <Notes isAppWindow testID="notes" report={report} />
    </Window>,
  );
} else {
  render(
    <WindowFrame title={t`Notes`} isAppWindow testID="notes">
      <Text role="status" className="p-5">
        {db?.reason === "newer" ? (
          <Tr>A newer version of Notes saved this library. Update Notes to open it.</Tr>
        ) : db?.reason === "noRoom" ? (
          <Tr>Free up disk space, then reopen Notes so it can back up your library.</Tr>
        ) : (
          <Tr>Couldn’t open the notes library. Check that you have the latest version of Notes and try again.</Tr>
        )}
      </Text>
    </WindowFrame>,
  );
}
