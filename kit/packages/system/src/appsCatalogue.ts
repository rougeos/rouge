// A source's catalogue and the pictures of apps, as the apps service hands them to Software, which
// cannot open a catalogue's folder (T516, T2377): `Text` and `Art` of com.rougeos.Apps.
//
// Nothing is whole before the service's final `done`. Every other end makes what came before void:
// pictures are therefore handed over only with `done`, and the parts of a text are provisional until
// then. Nothing here is asked again by itself, and aborting `signal` closes the connection, which
// ends the service's work.
//
// What is in the text and in the pictures is a stranger's: nothing is looked at here.
import { appsService, appsServiceError, type AppSource, type AppsServiceError } from "./appsService.ts";
import { followService, type NotSentReason, type ServiceMethod, type UnknownReason } from "./serviceCall.ts";
import { countOf, fieldsOf, oneOf, textOf } from "./serviceRead.ts";

/** The catalogue that the two marks of one `list` name. */
export interface CatalogueOf {
  readonly source: string;
  readonly sourceMark: string;
  readonly catalogueMark: string;
}

/** `undefined`: there is nothing of this source to ask for, as a catalogue or a mark is missing or the
 *  catalogue is of another source than the one there is now. `refresh` it, and `list` again. */
export function catalogueOf(source: AppSource): CatalogueOf | undefined {
  const { mark, catalogue } = source;
  if (mark.kind !== "value" || catalogue.kind !== "value") return undefined;
  const { mark: catalogueMark, sourceMark } = catalogue.value;
  if (catalogueMark.kind !== "value" || sourceMark.kind !== "value" || sourceMark.value !== mark.value) return undefined;
  return { source: source.name, sourceMark: mark.value, catalogueMark: catalogueMark.value };
}

/** How a read ended when it is not done. What it gave before is void. */
export type CatalogueReadStop =
  /** Another catalogue or source is there. Call `list` again. */
  | { readonly kind: "changed" }
  /** Too many calls are open: ask again once one of yours has ended. */
  | { readonly kind: "busy" }
  /** No `done` came. `closed`: the service stopped, or a part was not taken in time. `stopped`: by
   *  your signal. `unreadable`: what came is not what the interface promises. */
  | { readonly kind: "interrupted"; readonly reason: UnknownReason }
  /** Nothing reached the service. */
  | { readonly kind: "notSent"; readonly reason: NotSentReason }
  /** The service's error. `UnknownSource`: call `list` again. `Failed`: it cannot be read, and asking
   *  again for the same marks does not help. */
  | { readonly kind: "failed"; readonly error: Exclude<AppsServiceError, "Busy"> };

/** The side of a picture, in pixels, as the catalogue declares it. The file is passed on as it is and
 *  not measured, so it can be another size. */
export type ArtSize = 64 | 128;

export interface Art {
  /** `svg`: only for an installed app, and good for any size. */
  readonly kind: "png" | "svg";
  readonly bytes: Uint8Array;
}

export interface CataloguePicture {
  readonly name: string;
  readonly size: ArtSize;
  /** `undefined`: there is none to give. That is about this one row only. */
  readonly art: Art | undefined;
}

/** An installed app as `list` names it: its `id`, `place` and `commit`. */
export interface InstalledIconOf {
  readonly id: string;
  readonly place: "account" | "image";
  readonly commit: string;
}

export interface InstalledPicture {
  readonly app: InstalledIconOf;
  readonly size: ArtSize;
  /** As `CataloguePicture.art`; also for an app updated or removed since that `list`. */
  readonly art: Art | undefined;
}

/** What the service gives at most: the whole text, and one part or picture. */
const TEXT_BYTES = 16 << 20;
const PART_BYTES = 512 << 10;

interface Answer {
  readonly end: "done" | "changed" | undefined;
}

function endOf(v: unknown): Answer["end"] {
  if (v === undefined) return undefined;
  const end = oneOf(v, ["done", "changed"]);
  if (end === "not-known") throw new Error("not an end");
  return end;
}

function bytesOf(v: unknown): Buffer {
  const bytes = Buffer.from(textOf(v), "base64");
  if (bytes.length === 0 || bytes.length > PART_BYTES) throw new Error("not a part");
  return bytes;
}

/** Follows a call to its last answer. `read` takes each answer's parameters and throws at one that
 *  breaks the promise; `end` is what the last one said. */
async function follow<P extends object>(
  method: Omit<ServiceMethod<P, Answer>, "service">, parameters: P, signal: AbortSignal | undefined,
): Promise<{ readonly kind: "done" } | CatalogueReadStop> {
  let isEndedEarly = false;
  const result = await followService({ ...method, service: appsService.list.service }, parameters, {
    signal,
    onProgress: ({ end }) => {
      isEndedEarly ||= end !== undefined;
    },
  });
  if (result.kind === "notSent") return result;
  if (result.kind === "unknown") return { kind: "interrupted", reason: result.reason };
  if (result.kind === "failed") {
    const error = appsServiceError(result.error);
    return error === "Busy" ? { kind: "busy" } : { kind: "failed", error };
  }
  if (isEndedEarly || result.value.end === undefined) return { kind: "interrupted", reason: "unreadable" };
  return { kind: result.value.end };
}

/** The catalogue's `appstream.xml.gz`, as it is. Each part is given to `onPart` with the size of the
 *  whole file (at most 16 MiB), the same each time. The parts add up to it when, and only when, this
 *  answers `done`: keep nothing of them for any other end. What `onPart` throws rejects, and ends the
 *  read. One text at a time: `busy`. */
export async function readCatalogueText(
  of: CatalogueOf,
  options: { readonly signal?: AbortSignal; readonly onPart: (part: Uint8Array, size: number) => void },
): Promise<{ readonly kind: "done"; readonly size: number } | CatalogueReadStop> {
  const { signal, onPart } = options;
  let size: number | undefined;
  let taken = 0;
  let thrown: { readonly error: unknown } | undefined;
  const read = (parameters: unknown): Answer => {
    const o = fieldsOf(parameters);
    const end = endOf(o.end);
    if (end !== undefined) {
      if (o.bytes !== undefined) throw new Error("a part and an end");
      if (end === "done" && taken !== size) throw new Error("not the whole file");
      return { end };
    }
    const total = countOf(o.size);
    if (total > TEXT_BYTES || (size !== undefined && total !== size)) throw new Error("not the file's size");
    const part = bytesOf(o.bytes);
    size = total;
    taken += part.length;
    if (taken > size) throw new Error("more than the file");
    try {
      onPart(part, size);
    } catch (error) {
      thrown = { error };
      throw error;
    }
    return { end };
  };
  const end = await follow(
    { method: "Text", read },
    { source: of.source, source_mark: of.sourceMark, catalogue_mark: of.catalogueMark },
    signal,
  );
  if (thrown) throw thrown.error;
  // A `done` was checked against `size` as it was read.
  return end.kind === "done" ? { kind: "done", size: size! } : end;
}

/** One call of `Art` for `count` pictures: each of them once, in the order asked. */
async function readArt(
  parameters: object, count: number, signal: AbortSignal | undefined,
): Promise<{ readonly kind: "done"; readonly art: readonly (Art | undefined)[] } | CatalogueReadStop> {
  const art = new Map<number, Art | undefined>();
  const read = (answer: unknown): Answer => {
    const o = fieldsOf(answer);
    const end = endOf(o.end);
    if (end !== undefined) {
      if (o.picture !== undefined) throw new Error("a picture and an end");
      if (end === "done" && art.size !== count) throw new Error("not every picture");
      return { end };
    }
    const picture = fieldsOf(o.picture);
    const item = countOf(picture.item);
    if (item >= count || art.has(item)) throw new Error("not one that was asked for");
    if ((picture.bytes === undefined) === (picture.bytes_missing === undefined)) throw new Error("bytes or why not");
    // A kind that a later service may add cannot be drawn here: none, for that row.
    const kind = picture.bytes === undefined ? "not-known" : oneOf(picture.kind, ["png", "svg"]);
    art.set(item, kind === "not-known" ? undefined : { kind, bytes: bytesOf(picture.bytes) });
    return { end };
  };
  const end = await follow({ method: "Art", read }, parameters, signal);
  return end.kind === "done" ? { kind: "done", art: Array.from({ length: count }, (_, i) => art.get(i)) } : end;
}

/** Pictures of a source's catalogue, 1 to 24 in one call, by the file names that its entries give
 *  under `<icon type="cached">` of this size, never made from an app's id. Software can have three
 *  such calls open, and beside them one that asks for a single picture: `busy`. */
export async function readCatalogueArt(
  size: ArtSize, of: CatalogueOf, names: readonly string[], options: { readonly signal?: AbortSignal } = {},
): Promise<{ readonly kind: "done"; readonly pictures: readonly CataloguePicture[] } | CatalogueReadStop> {
  const catalogue = { source: of.source, source_mark: of.sourceMark, catalogue_mark: of.catalogueMark, names };
  const end = await readArt({ size, catalogue }, names.length, options.signal);
  return end.kind === "done" ? { kind: "done", pictures: names.map((name, i) => ({ name, size, art: end.art[i] })) } : end;
}

/** The icons of installed apps, 1 to 16 in one call, each out of the very build that `list` named. */
export async function readInstalledArt(
  size: ArtSize, apps: readonly InstalledIconOf[], options: { readonly signal?: AbortSignal } = {},
): Promise<{ readonly kind: "done"; readonly pictures: readonly InstalledPicture[] } | CatalogueReadStop> {
  // A copy: the caller's list may carry more than the call takes, and may change while this waits.
  const asked = apps.map(({ id, place, commit }) => ({ id, place, commit }));
  const end = await readArt({ size, installed: asked }, asked.length, options.signal);
  return end.kind === "done" ? { kind: "done", pictures: asked.map((app, i) => ({ app, size, art: end.art[i] })) } : end;
}
