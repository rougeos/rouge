// What an app's access to the person's folders is called (T2882): the first-start dialog says it of
// what is asked, Settings and the app store of what was given. The folders have the names Files and
// the Dock give them. A name inside a folder is the app's own text: it is quoted, cut and set apart.
import { currentLanguage, languageTag, plural, t, type Msg, type Text } from "@rouge-kit/intl";
import type { AskedFolder } from "./permissionQuestions.ts";
import { foreignName } from "./strangerName.ts";

export interface FolderAccessWords {
  /** What can be done and where: "Read and write files in Downloads". It may have two lines. */
  readonly sentence: Msg;
  /** With four folders or more, some of them only seen, the sentence counts them and this names them. */
  readonly names: Text | undefined;
}

/** U+200E. Every language we ship is written left to right. */
const LTR = "\u200E";

/** The person's standard folders, as Flatpak names them and as folders of theirs (`~/files/…`). */
function standardName(base: string): Msg | undefined {
  switch (base) {
    case "xdg-documents": case "~/files/Documents": return t`Documents`;
    case "xdg-download": case "~/files/Downloads": return t`Downloads`;
    case "~/files/Projects": return t`Projects`;
    case "xdg-pictures": case "~/files/Pictures": return t({ context: "folder" })`Pictures`;
    case "xdg-music": case "~/files/Music": return t({ context: "folder" })`Music`;
    case "xdg-videos": case "~/files/Videos": return t({ context: "folder" })`Videos`;
    case "xdg-desktop": case "~/files/Desktop": return t({ context: "folder" })`Desktop`;
    default: return undefined;
  }
}

/** How much of a path a folder's own row holds: all of any real one. The row draws what fits; the
 *  tooltip and a screen reader have the rest, for the end can be the part that matters. */
const ROW_MAX = 1000;

/** A name that is the app's own text. */
function appText(text: string, most: number | undefined): string {
  const inner = foreignName(text, most) ?? "…";
  return t.string`“${inner}”`;
}

// The list and the sentence around it put a whole value in an isolate, which takes its direction
// from the first letter: a name in a script written the other way would turn the list around, or
// run into the next name. A left-to-right mark on each side of the app's text holds it in its place.
const held = (text: string): string => `${LTR}${text}${LTR}`;

/** A folder in one of the person's, as a path: where it is comes first, so that a long name cut at its
 *  end still says it. */
function folderInside(folder: string, below: string, most: number | undefined): string {
  return held(appText(`${folder}/${foreignName(below) === undefined ? "…" : below}`, most));
}

function folderName(name: string, most?: number): string {
  const parts = name.split("/").filter(part => part !== "");
  const isOwn = parts.length > 2 && parts[0] === "~" && parts[1] === "files";
  const depth = isOwn ? 3 : 1;
  const standard = standardName(parts.slice(0, depth).join("/"));
  const below = parts.slice(depth).join("/");
  if (standard !== undefined) {
    return below === "" ? String(standard) : folderInside(String(standard), below, most);
  }
  // A folder of the person's that is no standard one is said without `~/files`; anything else as it is.
  if (!isOwn) {
    return held(appText(name, most));
  }
  return below === "" ? held(appText(parts[2]!, most)) : folderInside(parts[2]!, below, most);
}

/** Whether the question is about all of the person's folders. */
export const isEveryFolder = (folders: readonly AskedFolder[] | undefined): boolean =>
  folders === undefined || folders.length === 0 || folders.some(folder => folder.name === "files");

/** One folder's own row, where each has its switch (T2891). It is on one line: in every language the
 *  folder comes last, so that what is cut of a long name is its end and never what the app may do. A
 *  folder that is made is for the app to read and write. */
export function folderRowWords({ name, level, willBeMade }: AskedFolder): Msg {
  const changeable = folderName(name, ROW_MAX);
  const visible = changeable;
  if (willBeMade) {
    return t({ note: "A switch: the app gets a new folder. The folder's name comes last, for a long one is cut at its end" })`Create folder ${changeable}`;
  }
  return level === "write" ? t`Read and write files in ${changeable}` : t`Only read files in ${visible}`;
}

/** `folders` is the permission service's list: none twice, none inside another of the same or a
 *  higher level, in the order to show them. `files` stands for all. Left out: all, to see and change. */
export function folderAccessWords(folders: readonly AskedFolder[] | undefined): FolderAccessWords {
  const every = folders?.find(folder => folder.name === "files");
  const named = folders?.filter(folder => folder.name !== "files") ?? [];
  const changed = named.filter(folder => folder.level === "write");
  const seen = named.filter(folder => folder.level === "read");
  // Of four or more in one sentence: a plain list, without an "and", which is shorter.
  const isPlain = named.length > 3 && (changed.length === 0 || seen.length === 0);
  const list = new Intl.ListFormat(languageTag(currentLanguage()), isPlain ? { type: "unit", style: "short" } : undefined);
  const changeable = list.format(changed.map(folder => folderName(folder.name)));
  // A folder that one to be changed lies in is only seen apart from that one.
  const visible = list.format(seen.map(({ name }) => {
    const folder = folderName(name);
    return changed.some(inner => inner.name.startsWith(`${name}/`)) ? t.string`the rest of ${folder}` : folder;
  }));
  const one = (sentence: Msg): FolderAccessWords => ({ sentence, names: undefined });

  if (isEveryFolder(folders)) {
    if (every?.level !== "read") {
      return one(t`Read and write files in your folders`);
    }
    return one(changed.length === 0
      ? t`Read files in your folders`
      : t`Read and write files in ${changeable}\nOnly read files in your other folders`);
  }
  const count = named.length;
  if (changed.length > 0 && seen.length > 0) {
    return count <= 3
      ? one(t`Read and write files in ${changeable}\nOnly read files in ${visible}`)
      : { sentence: t`Use files in ${plural(count, { one: "# of your folders", other: "# of your folders" })}`, names: t`Read and write: ${changeable}\nOnly read: ${visible}` };
  }
  return one(changed.length > 0 ? t`Read and write files in ${changeable}` : t`Read files in ${visible}`);
}
