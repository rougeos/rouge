// Sentences that the Trash's dialogs put together.
import { currentLanguage, languageTag, plural, t, type Text } from "@rouge-kit/intl";
import { fileDate } from "./filesTable.tsx";
import type { ConfirmedTrash } from "./folderCache.ts";
import { keyLabel } from "./useTrash.ts";

type Twin = ConfirmedTrash["twin"];

// As many as a sentence can name and still be read.
const NAMED = 3;

// Two whole sentences, one after the other.
export function followed(text: Text, next: Text): Text {
  return t`${text} ${next}`;
}

// Where an item was and when it went, as its twin needs them said.
function place({ folder }: NonNullable<Twin>) {
  return folder === undefined ? t.string`Unknown` : folder ? folder.split("/").map(keyLabel).join("/") : t.string`Files`;
}

function time({ trashedAt }: NonNullable<Twin>) {
  return trashedAt === undefined ? t.string`Unknown` : fileDate(trashedAt);
}

// What tells an item from another of its name, after a sentence about it.
export function told(text: Text, twin: Twin): Text {
  if (!twin) return text;
  const folder = place(twin);
  const date = time(twin);
  const from = twin.show === "date" ? text : followed(text, t`Original folder: ${folder}.`);
  return twin.show === "folder" ? from : followed(from, t`Date trashed: ${date}.`);
}

function named({ name, twin }: { readonly name: string; readonly twin?: Twin }) {
  const quoted = t.string`“${name}”`;
  if (!twin) return quoted;
  const mark = twin.show === "folder" ? place(twin) : twin.show === "date" ? time(twin) : `${place(twin)}, ${time(twin)}`;
  return t.string`${quoted} (${mark})`;
}

// The items by name, and how many more there are.
export function nameList(items: readonly { readonly name: string; readonly twin?: Twin }[]) {
  const listed = items.slice(0, NAMED).map(named);
  const rest = items.length - listed.length;
  if (rest) listed.push(t.string`${plural(rest, { one: "# more item", other: "# more items" })}`);
  return new Intl.ListFormat(languageTag(currentLanguage())).format(listed);
}
