// @rouge-kit/fs: what Node's own calls cannot do safely with a person's files (D505).
export { copyWithoutReplacing } from "./copyWithoutReplacing.ts";
export type { CopyOptions, CopyProgress, CopyResult } from "./copyWithoutReplacing.ts";
export type { EntryName } from "./entry.ts";
export { identifyEntries } from "./identifyEntries.ts";
export type { DirectoryIdentities, EntryIdentity, Identity } from "./identifyEntries.ts";
export { moveToTrash } from "./moveToTrash.ts";
export type { TrashedFrom, TrashResult } from "./moveToTrash.ts";
export { moveWithoutReplacing } from "./moveWithoutReplacing.ts";
export type { Entry, MoveResult } from "./moveWithoutReplacing.ts";
export { openRegularFile } from "./openRegularFile.ts";
export type { FileFacts, OpenFile, OpenResult } from "./openRegularFile.ts";
export { putBack } from "./putBack.ts";
export type { PutBackOptions, PutBackResult } from "./putBack.ts";
export { readTrashRecord } from "./readTrashRecord.ts";
export type { TrashRecord, TrashRecordResult } from "./readTrashRecord.ts";
export { renameWithoutReplacing } from "./renameWithoutReplacing.ts";
export type { RenameResult } from "./renameWithoutReplacing.ts";
