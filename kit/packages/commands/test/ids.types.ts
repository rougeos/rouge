// The id rule in the types (src/command.ts, `CommandId`; D220): `npm run typecheck` checks this
// file, and each line under a @ts-expect-error must be an error. `command()` refuses the same
// ids at run time (test/stroke.test.mjs).
import { command, type Command } from "../src/command.ts";

//
// Constants.
//

// The id keeps its literal type, which the shortcut table is keyed by.
export const NewFolder: Command<"file.newFolder"> = command("file.newFolder", { title: "New Folder" });
export const Back: Command<"go.back"> = command("go.back", { title: "Back" });
export const Wide: Command<"view.asColumns2.wide"> = command("view.asColumns2.wide", { title: "Wide" });

// @ts-expect-error A hyphen inside a part.
export const Hyphen = command("file.new-folder", { title: "New Folder" });
// @ts-expect-error A part that starts upper case.
export const Upper = command("file.NewFolder", { title: "New Folder" });
// @ts-expect-error The group starts upper case.
export const UpperGroup = command("File.newFolder", { title: "New Folder" });
// @ts-expect-error An underscore.
export const Underscore = command("edit.select_all", { title: "Select All" });
// @ts-expect-error One part.
export const OnePart = command("file", { title: "File" });
// @ts-expect-error An empty part.
export const Empty = command("file..new", { title: "New" });
// @ts-expect-error A part that starts with a digit.
export const Digit = command("file.2up", { title: "Two Up" });

// An id the types cannot see (a plain string) is left to the check at run time.
const computed: string = ["file", "rename"].join(".");
export const Computed = command(computed, { title: "Rename" });
