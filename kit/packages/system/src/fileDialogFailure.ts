// The last file dialog for another app that the desktop's portal could not serve: the file
// `rouge-portal` writes for the desktop's one program (desktop/portal/docs/file-dialogs.md, section 13).
// It says which app and which of three cases, never a word of the app's.
import { fieldsOf, countOf, textOf } from "./serviceRead.ts";
import { followStateFile } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";

export interface FileDialogFailure {
  /** Of the portal's program that wrote it; with `number` it tells one from the next. */
  readonly run: string;
  readonly number: number;
  /** The id of the app that asked, as the portal's front end knows it. */
  readonly app: string;
  /** `open`, `save`: no dialog, or it went before a choice. `choice`: the person had chosen, and
   *  the app was not given it. */
  readonly case: "open" | "save" | "choice";
}

const MAX_FILE = 4096;
const CASES = ["open", "save", "choice"] as const;

function readFailure(text: string): FileDialogFailure {
  const o = fieldsOf(JSON.parse(text));
  const said = CASES.find(known => known === o.case);
  if (o.version !== 1 || said === undefined) throw new Error("not understood");
  return { run: textOf(o.run), number: countOf(o.number), app: textOf(o.app), case: said };
}

export const fileDialogFailure: OwnSource<FileDialogFailure> = {
  family: "fileDialogFailure",
  name: "fileDialogFailure",
  observe: (onValue, onNoService, onUnknown) => {
    const folder = process.env.XDG_RUNTIME_DIR;
    if (!folder) {
      let isOver = false;
      queueMicrotask(() => {
        if (!isOver) onNoService();
      });
      return () => {
        isOver = true;
      };
    }
    const followed = followStateFile({ file: `${folder}/rouge-portal/failed-dialog.json`, maxBytes: MAX_FILE, read: readFailure }, onValue, onNoService, onUnknown);
    return followed.end;
  },
};
