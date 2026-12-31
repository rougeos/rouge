// What the person said yes to of their folders (T2882): from the answers service's words to the list
// that `folderAccessWords` takes, and from a chosen list back to the words of one Save. This is what
// was granted; what a build asks for is `AskedFolder` (permissionQuestions.ts).
//
// The words are `files`, which is all folders to see and change, and one for each folder:
// `folder:rw:NAME` or `folder:ro:NAME`. All after the second colon is the name as it is.
import type { AnswersService, AppAnswers, FolderWordName } from "./answersService.ts";

export interface GrantedFolder {
  /** As Flatpak writes it, a folder of the person's own as `~/user/…`, `user` for all. */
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
/** The service's order. What is not here comes after, by name. */
const ORDER = ["user", "Documents", "Downloads", "Projects", "Pictures", "Music", "Videos", "Desktop"];
const FLATPAK: Readonly<Record<string, string>> = {
  "xdg-documents": "Documents", "xdg-download": "Downloads", "xdg-pictures": "Pictures", "xdg-music": "Music",
  "xdg-videos": "Videos", "xdg-desktop": "Desktop",
};

function folderOf(word: string): GrantedFolder | undefined {
  const [, short, name] = /^folder:(rw|ro):([\s\S]+)$/.exec(word) ?? [];
  return name === undefined ? undefined : { name, level: LEVELS[short as keyof typeof LEVELS] };
}

function placeOf(name: string): number {
  const at = ORDER.indexOf(FLATPAK[name] ?? (name === "user" ? name : name.replace(/^~\/user\//, "")));
  return at < 0 ? ORDER.length : at;
}

/** As the service lists folders: none twice, none inside another of the same or a higher level. */
function listed(folders: readonly GrantedFolder[]): readonly GrantedFolder[] {
  const isCovered = ({ name, level }: GrantedFolder) => folders.some(other =>
    (other.name === name ? level === "read" && other.level === "write"
      : (other.name === "user" || name.startsWith(`${other.name}/`)) && (level === "read" || other.level === "write")));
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
  return folders.some(({ name, level }) => name === "user" && level === "write") ? ALL : { kind: "given", folders };
}

/** The words of the one Save that leaves the app with `chosen`: all of them are kept or none.
 *  `app` is what the service says now; send the Save with that reading's revision. An empty list
 *  gives nothing. A service from before the folders' words refuses a list (`unknownWord`), and
 *  keeps nothing of it. */
export function folderSaveWords(app: Pick<AppAnswers, "folderAnswers">, chosen: Exclude<GrantedFolders, { readonly kind: "notKnown" }>): FolderSave {
  if (chosen.kind === "given" && chosen.folders === undefined) {
    return [{ word: "files", yes: true }];
  }
  const wanted = chosen.kind === "given" ? chosen.folders! : [];
  const yes = new Set<FolderWordName>(wanted.map(({ name, level }) => `folder:${level === "write" ? "rw" : "ro"}:${name}` as const));
  // Every other folder word that is, or may be, a yes is said no to.
  const no = (app.folderAnswers ?? []).flatMap(({ word, state }) =>
    (word !== "files" && state !== "no" && state !== "unanswered" && !yes.has(word) ? [word] : []));
  return [{ word: "files", yes: false }, ...[...yes].map(word => ({ word, yes: true })), ...no.map(word => ({ word, yes: false }))];
}
