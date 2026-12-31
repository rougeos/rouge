// What an app's access to the person's folders is called (T2882): the first-start dialog says it of
// what is asked, Settings and the app store of what was given. The folders have the names Files and
// the Dock give them. A name inside a folder is the app's own text: it is quoted, cut and set apart.
import { currentLanguage, languageTag, plural, t, type Msg, type Text } from "@rouge-kit/intl";
import type { AskedFolder } from "./permissionQuestions.ts";
import { foreignName } from "./strangerName.ts";

export interface FolderAccessWords {
  /** What can be done and where: "See and change files in Downloads". It may have two lines. */
  readonly sentence: Msg;
  /** With four folders or more the sentence counts them, and this names them: the line under it. */
  readonly names: Text | undefined;
}

/** U+200E. Every language we ship is written left to right. */
const LTR = "\u200E";

/** The person's standard folders, as Flatpak names them and as a folder of the home. */
function standardName(base: string): Msg | undefined {
  switch (base) {
    case "xdg-documents": case "~/Documents": return t`Documents`;
    case "xdg-download": case "~/Downloads": return t`Downloads`;
    case "xdg-projects": case "~/Projects": return t`Projects`;
    case "xdg-pictures": case "~/Pictures": return t({ context: "folder" })`Pictures`;
    case "xdg-music": case "~/Music": return t({ context: "folder" })`Music`;
    case "xdg-videos": case "~/Videos": return t({ context: "folder" })`Videos`;
    case "xdg-desktop": case "~/Desktop": return t({ context: "folder" })`Desktop`;
    default: return undefined;
  }
}

function folderName(name: string): string {
  const parts = name.split("/").filter(part => part !== "");
  const isOfHome = parts[0] === "~";
  const depth = isOfHome ? 2 : 1;
  const standard = standardName(parts.slice(0, depth).join("/"));
  const rest = parts.slice(standard ? depth : isOfHome ? 1 : 0).join("/");
  if (standard !== undefined && rest === "") {
    return String(standard);
  }
  const inner = foreignName(rest) ?? "…";
  const folder = String(standard);
  // The list and the sentence around it put a whole value in an isolate, which takes its direction
  // from the first letter: a name in a script written the other way would turn the list around, or
  // run into the next name. A left-to-right mark on each side holds it in its place.
  const quoted = standard === undefined ? t.string`“${inner}”` : t.string`“${inner}” in ${folder}`;
  return `${LTR}${quoted}${LTR}`;
}

/** Whether the question is about all of the person's folders. */
export const isEveryFolder = (folders: readonly AskedFolder[] | undefined): boolean =>
  folders === undefined || folders.length === 0 || folders.some(folder => folder.name === "user");

/** `folders` is the permission service's list: none twice, none inside another of the same or a
 *  higher level, in the order to show them. `user` stands for all. Left out: all, to see and change. */
export function folderAccessWords(folders: readonly AskedFolder[] | undefined): FolderAccessWords {
  const every = folders?.find(folder => folder.name === "user");
  const named = folders?.filter(folder => folder.name !== "user") ?? [];
  const changed = named.filter(folder => folder.level === "write");
  const seen = named.filter(folder => folder.level === "read");
  const list = new Intl.ListFormat(languageTag(currentLanguage()));
  const changeable = list.format(changed.map(folder => folderName(folder.name)));
  // A folder that one to be changed lies in is only seen apart from that one.
  const visible = list.format(seen.map(({ name }) => {
    const folder = folderName(name);
    return changed.some(inner => inner.name.startsWith(`${name}/`)) ? t.string`the rest of ${folder}` : folder;
  }));
  const one = (sentence: Msg): FolderAccessWords => ({ sentence, names: undefined });

  if (isEveryFolder(folders)) {
    if (every?.level !== "read") {
      return one(t`See and change files in your folders`);
    }
    return one(changed.length === 0
      ? t`See files in your folders`
      : t`See and change files in ${changeable}\nOnly see files in your other folders`);
  }
  const count = named.length;
  const isFew = count <= 3;
  if (changed.length > 0 && seen.length > 0) {
    return isFew
      ? one(t`See and change files in ${changeable}\nOnly see files in ${visible}`)
      : { sentence: t`Use files in ${plural(count, { one: "# of your folders", other: "# of your folders" })}`, names: t`See and change: ${changeable}\nOnly see: ${visible}` };
  }
  if (changed.length > 0) {
    return isFew
      ? one(t`See and change files in ${changeable}`)
      : { sentence: t`See and change files in ${plural(count, { one: "# of your folders", other: "# of your folders" })}`, names: changeable };
  }
  return isFew ? one(t`See files in ${visible}`) : { sentence: t`See files in ${plural(count, { one: "# of your folders", other: "# of your folders" })}`, names: visible };
}
