// Where an account keeps things (T2983, T2985). The account folder, ~, is called Home and nobody
// adds, renames or removes anything at its top. files, trash, apps and config stand in it, on the
// one mount of the account, so that a move between files and trash stays one rename.
import { homedir } from "node:os";
import { join } from "node:path";
import { FILES_FOLDER } from "@rouge-kit/system";

export const accountFolder = () => homedir();

/** The person's own files, which the interface calls Files. */
export const filesFolder = () => join(accountFolder(), FILES_FOLDER);
