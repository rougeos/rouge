// Where an Open or Save dialog begins when the app that asked named no folder (T3241). Nothing here
// reads or writes: dialogFolders.ts does, and dialogRequest.ts tries the folders in order.
import type { FileFilter } from "@rouge-kit/apps";

/** The folders of the account that suit a kind of file, by their names in `folders.standard`. */
export type KindFolder = "documents" | "projects" | "pictures" | "music" | "videos";

// Source code is also text in the MIME database, so it is listed and asked first. These are the
// database's own kinds; a kind it has no name for is treated as the text or data it is.
export const CODE_KINDS = [
  "text/x-csrc", "text/x-chdr", "text/x-c++src", "text/x-c++hdr", "text/x-objcsrc", "text/x-java",
  "text/x-python", "text/x-python3", "text/rust", "text/x-go", "text/javascript", "application/javascript",
  "application/x-ruby", "application/x-shellscript", "application/x-perl", "application/x-php",
  "text/x-csharp", "text/x-kotlin", "text/x-scala", "text/x-lua", "application/sql", "text/x-haskell",
  "text/x-makefile", "text/x-cmake", "text/x-meson", "text/css",
];

// Documents that are not text by their name: PDF, office files and their like.
export const DOCUMENT_KINDS = [
  "application/pdf", "application/rtf", "application/epub+zip", "application/msword",
  "application/vnd.ms-excel", "application/vnd.ms-powerpoint",
  "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
  "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
  "application/vnd.openxmlformats-officedocument.presentationml.presentation",
  "application/vnd.oasis.opendocument.text", "application/vnd.oasis.opendocument.spreadsheet",
  "application/vnd.oasis.opendocument.presentation", "application/vnd.oasis.opendocument.graphics",
];

const MEDIA = { image: "pictures", audio: "music", video: "videos" } as const;

// What is asked of the database about names, in the order of `kindsOfNames`.
export const NAME_FILTERS = [
  CODE_KINDS, ["image/*"], ["audio/*"], ["video/*"], [...DOCUMENT_KINDS, "text/*"],
].map(kinds => ({ kinds, patterns: [] }));

/** The folder for a name that fits these of `NAME_FILTERS`. Code wins over the text it also is,
 *  and an SVG picture over its XML. A name the database reads as a video and as text (`.ts`) says
 *  nothing. */
export function folderOfMatches(fits: readonly boolean[]): KindFolder | undefined {
  const [code, image, audio, video, document] = fits;
  if (code) return "projects";
  if (video && document) return;
  return image ? "pictures" : audio ? "music" : video ? "videos" : document ? "documents" : undefined;
}

/** The folder for a MIME type, or `type/*`, as an app's filter names it. */
export function folderOfKind(kind: string): KindFolder | undefined {
  const name = kind.toLowerCase();
  if (CODE_KINDS.includes(name)) return "projects";
  const type = name.split("/", 1)[0];
  if (Object.hasOwn(MEDIA, type)) return MEDIA[type as keyof typeof MEDIA];
  if (type === "text" || DOCUMENT_KINDS.includes(name)) return "documents";
}

/** A name that a glob such as `*.png` or `*.[pP][nN][gG]` would match, to ask the database about.
 *  None for a glob that is for every name, or that only says what a name is not. */
export function sampleName(pattern: string): string | undefined {
  if (/\[[!^]/.test(pattern)) return;
  const name = pattern.replace(/\[([^\]]+)\]/g, (_, set: string) => set.match(/\p{Ll}/u)?.[0] ?? set[0])
    .replace(/[*?]/g, "x");
  return /^[x.]*$/.test(name) ? undefined : name;
}

const isEveryFile = ({ kinds, patterns }: Pick<FileFilter, "kinds" | "patterns">) =>
  patterns.includes("*") || kinds.some(kind => kind === "*/*" || kind.toLowerCase() === "application/octet-stream");

// One folder only if all that is known says the same.
function agreed(found: readonly (KindFolder | undefined)[]) {
  const known = new Set(found.filter(folder => folder !== undefined));
  return known.size === 1 ? [...known][0] : undefined;
}

export interface KindRequest {
  readonly filters: readonly Pick<FileFilter, "kinds" | "patterns">[];
  /** The filter the app named as the one to begin with. */
  readonly filter: number | undefined;
  /** The name proposed for a Save. */
  readonly name: string | undefined;
}

/** The folder that the request's kinds point at: its current filter's, else all its filters', else
 *  its proposed name's. A filter for every file says nothing. `ofNames` asks the MIME database. */
export async function kindFolder(
  { filters, filter, name }: KindRequest,
  ofNames: (names: readonly string[]) => Promise<readonly (KindFolder | undefined)[]>,
): Promise<KindFolder | undefined> {
  const current = filter === undefined ? undefined : filters[filter];
  for (const tier of [current ? [current] : [], filters]) {
    const said = tier.filter(each => !isEveryFile(each));
    const names = said.flatMap(each => each.patterns.flatMap(pattern => sampleName(pattern) ?? []));
    const byName = names.length ? await ofNames(names) : [];
    const folder = agreed([...said.flatMap(each => each.kinds.map(folderOfKind)), ...byName]);
    if (folder) return folder;
  }
  return name ? (await ofNames([name]))[0] : undefined;
}

/** The folders to try, in order, each a key from the Files folder; the Files folder itself is what
 *  is left when none of them opens. */
export function startFolders({ remembered, kind, isSaving, folders }: {
  readonly remembered: string | undefined;
  readonly kind: KindFolder | undefined;
  readonly isSaving: boolean;
  readonly folders: Partial<Record<KindFolder, string>>;
}): string[] {
  const found = [remembered, kind && folders[kind], isSaving ? folders.documents : undefined];
  return [...new Set(found.filter(path => path !== undefined))];
}

/** The folder to remember for a confirmed choice: the one saved into, or that holds what was chosen.
 *  The Trash is no memory. */
export function folderOfChoice(target: string): string | undefined {
  const slash = target.lastIndexOf("/");
  const folder = slash < 0 ? "" : target.slice(0, slash);
  if (folder.startsWith("/") || folder.split("/").some(part => /^\.Trash(-|$)/i.test(part))) return;
  return folder;
}
