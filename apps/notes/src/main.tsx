import { homedir } from "node:os";
import { Text, WindowFrame } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { setDb } from "@rouge-kit/live-query";
import { render } from "@rouge-kit/react";
import { openNotesDb } from "./library.ts";
import { Notes } from "./notes.tsx";

// Design previews open only the canvas's disposable database.
if (process.platform !== "linux") {
  throw new Error("Use the Notes canvas entry on this platform.");
}

const db = await openNotesDb(homedir()).catch(() => undefined);
if (db) {
  setDb(db);
  render(<Notes isAppWindow testID="notes" />);
} else {
  render(
    <WindowFrame title={t`Notes`} isAppWindow testID="notes">
      <Text role="status" className="p-5">
        <Tr>Couldn’t open the notes library. Check that you have the latest version of Notes and try again.</Tr>
      </Text>
    </WindowFrame>,
  );
}
