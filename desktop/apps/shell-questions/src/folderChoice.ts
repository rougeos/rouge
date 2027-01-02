// The folders that `files` asks for (T2891): which of them have rows of their own, whether each row
// has its own switch, and what a press then says of them. A system that keeps an answer for each
// folder says so in the question (`takesEachFolder`, T3235). One that does not takes one answer for
// all of them, and refuses a call that names folders.
import type { AskedFolder, AskedPermission, PermissionSaid } from "@rouge-kit/system";

/** What a folder's own switch is called in what is allowed. */
export const folderWord = (name: string): string => `folder:${name}`;

/** The folders that each have a row. Undefined: one row says them all, also where all of the
 *  person's folders are asked for or the list is not known, never less than a yes may give. */
export function rowFolders(folders: AskedPermission["folders"]): readonly AskedFolder[] | undefined {
  return folders === undefined || folders === "not-known" || folders.length === 0 || folders.some(({ name }) => name === "files") ? undefined : folders;
}

/** Whether each folder's row has a switch of its own. Else one switch stands for them all. */
export const isChosenByFolder = (files: AskedPermission | undefined): boolean =>
  files?.takesEachFolder === true && rowFolders(files.folders) !== undefined;

/** Whether a yes, with the switches as they are, gives the app any folder. */
export function isAnyFolderAllowed(files: AskedPermission | undefined, allowed: ReadonlySet<string>): boolean {
  return isChosenByFolder(files) ? rowFolders(files!.folders)!.some(({ name }) => allowed.has(folderWord(name))) : allowed.has("files");
}

/** What is said of `files`. With a system that takes each folder, every folder of the question is
 *  named, and the word's yes is a yes to any of them. */
export function filesSaid(files: AskedPermission, allowed: ReadonlySet<string>, isYes: boolean): PermissionSaid {
  const { word, folders, takesEachFolder } = files;
  if (takesEachFolder !== true || folders === undefined || folders === "not-known") {
    return { word, isYes: isYes && allowed.has(word) };
  }
  const isByFolder = isChosenByFolder(files);
  const said = folders.map(({ name }) => ({ name, isYes: isYes && allowed.has(isByFolder ? folderWord(name) : word) }));
  return { word, isYes: said.some((folder) => folder.isYes), folders: said };
}
