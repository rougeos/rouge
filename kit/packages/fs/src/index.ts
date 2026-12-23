// @rouge-kit/fs: what Node's own calls cannot do safely with a person's files (D505).
export type { EntryName } from "./entry.ts";
export { identifyEntries } from "./identifyEntries.ts";
export type { DirectoryIdentities, EntryIdentity, Identity } from "./identifyEntries.ts";
export { moveWithoutReplacing } from "./moveWithoutReplacing.ts";
export type { Entry, MoveResult } from "./moveWithoutReplacing.ts";
export { openRegularFile } from "./openRegularFile.ts";
export type { FileFacts, OpenFile, OpenResult } from "./openRegularFile.ts";
export { renameWithoutReplacing } from "./renameWithoutReplacing.ts";
export type { RenameResult } from "./renameWithoutReplacing.ts";
