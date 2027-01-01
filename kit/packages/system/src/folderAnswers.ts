// What the person said yes to of their folders (T2882): from the answers service's words to the list
// that `folderAccessWords` takes, and from a chosen list back to the words of one Save. This is what
// was granted; what a build asks for is `AskedFolder` (permissionQuestions.ts).
//
// The words are `files`, which is all folders to see and change, and one for each folder:
// `folder:rw:NAME` or `folder:ro:NAME`. All after the second colon is the name as it is.
import type { AnswersService, AppAnswers, FolderWordName } from "./answersService.ts";
import type { InstalledAccess } from "./appsService.ts";

export interface GrantedFolder {
  /** As Flatpak writes it, a folder of the person's own as `~/files/…`, `files` for all. */
  readonly name: string;
  readonly level: "read" | "write";
}

/** What the person has said yes to. What an app gets of it is never more than its build asks for. */
export type GrantedFolders =
  | { readonly kind: "none" }
  /** `folders` in the form `folderAccessWords` takes: left out, all of them to see and change. */
  | { readonly kind: "given"; readonly folders: readonly GrantedFolder[] | undefined }
  /** A word or a state that this file does not know may give something: say that it is not known. */
  | { readonly kind: "notKnown" };

/** The words of one Save, for `answersService.save`. */
export type FolderSave = Parameters<AnswersService["save"]>[1];

const ALL: GrantedFolders = { kind: "given", folders: undefined };
const LEVELS = { rw: "write", ro: "read" } as const;
/** The most folder words the service keeps of an app: a Save names no more, and it drops those a
 *  Save does not name when there would be more. */
const FOLDER_WORDS_MAX = 24;
/** The service's order. What is not here comes after, by name. */
const ORDER = ["files", "Documents", "Downloads", "Projects", "Pictures", "Music", "Videos", "Desktop"];
const FLATPAK: Readonly<Record<string, string>> = {
  "xdg-documents": "Documents", "xdg-download": "Downloads", "xdg-pictures": "Pictures", "xdg-music": "Music",
  "xdg-videos": "Videos", "xdg-desktop": "Desktop",
};

function folderOf(word: string): GrantedFolder | undefined {
  const [, short, name] = /^folder:(rw|ro):([\s\S]+)$/.exec(word) ?? [];
  return name === undefined ? undefined : { name, level: LEVELS[short as keyof typeof LEVELS] };
}

function placeOf(name: string): number {
  const at = ORDER.indexOf(FLATPAK[name] ?? (name === "files" ? name : name.replace(/^~\/files\//, "")));
  return at < 0 ? ORDER.length : at;
}

/** As the service lists folders: none twice, none inside another of the same or a higher level. */
function listed(folders: readonly GrantedFolder[]): readonly GrantedFolder[] {
  const isCovered = ({ name, level }: GrantedFolder) => folders.some(other =>
    (other.name === name ? level === "read" && other.level === "write"
      : (other.name === "files" || name.startsWith(`${other.name}/`)) && (level === "read" || other.level === "write")));
  return folders
    .filter((folder, at) => !isCovered(folder) && folders.findIndex(one => one.name === folder.name && one.level === folder.level) === at)
    .sort((a, b) => placeOf(a.name) - placeOf(b.name) || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}

/** What one app's answers give. An app that the service said no word about the folders for is
 *  `notKnown`. */
export function grantedFolders(app: Pick<AppAnswers, "folderAnswers">): GrantedFolders {
  const answers = app.folderAnswers;
  if (answers === undefined) {
    return { kind: "notKnown" };
  }
  const files = answers.find(answer => answer.word === "files");
  // All folders to see and change: nothing can add to that.
  if (files?.state === "yes") {
    return ALL;
  }
  const others = answers.filter(answer => answer.word !== "files");
  const isInDoubt = files?.state === "not-known"
    || others.some(({ word, state }) => state === "not-known" || (state === "yes" && folderOf(word) === undefined));
  if (isInDoubt) {
    return { kind: "notKnown" };
  }
  const folders = listed(others.flatMap(({ word, state }) => (state === "yes" ? [folderOf(word)!] : [])));
  if (folders.length === 0) {
    return { kind: "none" };
  }
  return { kind: "given", folders };
}

/** What the installed build gets, which is what an app has now. Its list is `gets`, not `folders`,
 *  so that it cannot be taken for what was said (`GrantedFolders`), which may hold folders that the
 *  build no longer asks for and that give nothing. */
export type BuildFolders =
  | { readonly kind: "none" }
  /** `gets` in the form `folderAccessWords` takes: left out, all of them to see and change. */
  | { readonly kind: "given"; readonly gets: readonly GrantedFolder[] | undefined }
  | { readonly kind: "notKnown" };

const isWithin = (inner: string, outer: string): boolean => outer === "files" || inner === outer || inner.startsWith(`${outer}/`);

/** The one rule of what the folder words give a build: cut to what the build asks, in place and in
 *  level. Where one lies in the other it gets the inner one, and changes it only if both say so. */
function cut(said: readonly GrantedFolder[], asked: readonly GrantedFolder[]): readonly GrantedFolder[] {
  return listed(said.flatMap(yes => asked.flatMap((ask): GrantedFolder[] => {
    const name = isWithin(yes.name, ask.name) ? yes.name : isWithin(ask.name, yes.name) ? ask.name : undefined;
    return name === undefined ? [] : [{ name, level: yes.level === "write" && ask.level === "write" ? "write" : "read" }];
  })));
}

/** `access` is the apps service's word on the installed build (`appsService.access`). */
export function foldersBuildGets(app: Pick<AppAnswers, "folderAnswers">, access: Pick<InstalledAccess, "asks" | "folders">): BuildFolders {
  const { asks, folders: asked } = access;
  if (asks.kind === "missing") {
    return { kind: "notKnown" };
  }
  // A build that does not ask for files gets none, whatever was said.
  if (!asks.value.includes("files")) {
    return { kind: "none" };
  }
  const said = grantedFolders(app);
  // A yes to `files` is not cut: it was said to all folders, and no update takes that away.
  if (said.kind === "given" && said.folders === undefined) {
    return { kind: "given", gets: undefined };
  }
  if (said.kind === "notKnown" || asked === "not-known") {
    return { kind: "notKnown" };
  }
  if (said.kind === "none") {
    return said;
  }
  const folders = said.folders!;
  const gets = asked === undefined ? folders : cut(folders, asked);
  return gets.length === 0 ? { kind: "none" } : { kind: "given", gets };
}

/** The words of the one Save that leaves the app with `chosen`: all of them are kept or none.
 *  `app` is what the service says now; send the Save with that reading's revision. `asked` is what
 *  the installed build asks for (`InstalledAccess.folders`): each of its folders is named, with a yes
 *  if it is chosen and a no if not, or it would be asked about again at the app's next update. Then
 *  the other folder words that are a yes now get a no, as far as a Save can name them: the service
 *  keeps no more, and drops those it does not name. An empty list as `chosen` gives nothing. A
 *  service from before the folders' words refuses them (`unknownWord`), and keeps nothing. */
export function folderSaveWords(
  app: Pick<AppAnswers, "folderAnswers">,
  chosen: Exclude<GrantedFolders, { readonly kind: "notKnown" }>,
  asked: InstalledAccess["folders"],
): FolderSave {
  const wordOf = ({ name, level }: GrantedFolder): FolderWordName => `folder:${level === "write" ? "rw" : "ro"}:${name}`;
  // Left out: all of them, so every folder of the build is chosen.
  const wanted = chosen.kind === "given" ? chosen.folders : [];
  const isChosen = ({ name, level }: GrantedFolder) =>
    wanted === undefined || wanted.some(one => one.name === name && (one.level === "write" || level === "read"));
  const said = new Map((Array.isArray(asked) ? asked as readonly GrantedFolder[] : []).map(folder => [wordOf(folder), isChosen(folder)]));
  wanted?.forEach(folder => said.set(wordOf(folder), true));
  for (const { word, state } of app.folderAnswers ?? []) {
    if (word !== "files" && state !== "no" && state !== "unanswered" && !said.has(word) && said.size < FOLDER_WORDS_MAX) {
      said.set(word, false);
    }
  }
  return [{ word: "files", yes: wanted === undefined }, ...[...said].map(([word, yes]) => ({ word, yes }))];
}
