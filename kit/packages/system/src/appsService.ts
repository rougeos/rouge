// The system's apps service, io.rouge.Apps (T807), as an app reads it: what is installed, what an
// app of a source is, and a source's catalogue fetched again. One file for every app that asks it
// (the App Store, Settings), so that a change of the service is made here once (T817). Its names
// and types are those of os/services/apps/io.rouge.Apps.varlink, which test/appsService.test.mjs
// holds this file to.
//
// Two rules of the service hold for every answer. A field it cannot give is left out, with the
// reason beside it: that is a `Given`, never an empty text or a zero. And it may say more than it
// used to: a field not known here is passed over, and a reason not known here is `not-known`.
//
// What an app may do here (`permissions` in Look, and Access) comes when the service gives it (T782).
import type { ServiceAddress, ServiceMethod } from "./serviceCall.ts";

/** A value, or why there is none. `not-known`: the service cannot tell, or gives a reason that this
 *  file does not have yet. */
export type Given<T, Reason extends string> =
  | { readonly kind: "value"; readonly value: T }
  | { readonly kind: "missing"; readonly reason: Reason | "not-known" };

export interface InstalledApp {
  readonly id: string;
  readonly name: Given<string, "not-given">;
  readonly version: Given<string, "not-given">;
  /** The source it came from: one that `sources` may not list. */
  readonly source: string;
  /** The exact build. */
  readonly commit: string;
  /** Bytes, without the runtimes it shares with others. */
  readonly disk: number;
  /** Which copy runs: the person's, or the one that comes with the system. */
  readonly place: "account" | "image";
  /** The system carries a copy, whichever one runs. */
  readonly isInImage: boolean;
  readonly isRunning: boolean;
  /** Whether its source has a newer build, as of when the source was last asked. */
  readonly hasUpdate: Given<boolean, "never-asked" | "not-offered" | "unknown-source" | "source-off">;
}

export interface AppCatalogue {
  /** The folder of its files, which a refresh replaces whole. */
  readonly path: string;
  /** When the source last answered: seconds since 1970. */
  readonly askedAt: number;
}

export interface AppSource {
  /** What `look` and `refresh` take. */
  readonly name: string;
  readonly title: string;
  readonly isOurs: boolean;
  /** False once it was turned off or removed in this account. */
  readonly isOn: boolean;
  readonly catalogue: Given<AppCatalogue, "never-fetched">;
}

export interface InstalledApps {
  readonly apps: readonly InstalledApp[];
  /** Bytes that the runtimes and extensions in the account take, all together. */
  readonly sharedDisk: Given<number, "not-measured">;
  readonly sources: readonly AppSource[];
}

/** What else an app brings, as the machine lacks it. */
export interface AppExtra {
  readonly id: string;
  readonly branch: string;
  readonly download: number;
  readonly disk: number;
  /** Only the person's languages are fetched, far less than the sizes say: not for a sum. */
  readonly isPartial: boolean;
}

export interface OfferedApp {
  readonly id: string;
  readonly source: string;
  readonly name: Given<string, "no-catalogue" | "not-listed">;
  readonly developer: Given<string, "no-catalogue" | "not-listed">;
  readonly commit: string;
  /** Bytes, for the app alone; the most it can be. */
  readonly download: number;
  readonly disk: number;
  readonly brings: readonly AppExtra[];
  /** Whether it can be installed, or why not. */
  readonly can: "yes" | "AlreadyInstalled" | "OtherSource" | "Reserved" | "NoRuntime" | "not-known";
}

export type CatalogueRefresh =
  /** `waiting`: another source's refresh is running. */
  | { readonly step: "waiting" | "asking" }
  /** 0 to 100: it never goes down, and may stand still. */
  | { readonly step: "fetching"; readonly percent: number }
  | { readonly step: "done"; readonly hasChanged: boolean }
  /** A step this app does not know: work goes on. */
  | { readonly step: "not-known" };

const PREFIX = "io.rouge.Apps";
const service: ServiceAddress = { interface: PREFIX, socket: { perPerson: "rouge-apps/apps" } };

export const appsService: {
  readonly list: ServiceMethod<Record<string, never>, InstalledApps>;
  readonly look: ServiceMethod<{ readonly id: string; readonly source: string }, OfferedApp>;
  /** Goes on when nobody follows it; asked again meanwhile, it joins the one that runs. */
  readonly refresh: ServiceMethod<{ readonly source: string }, CatalogueRefresh>;
} = {
  list: { service, method: "List", read: readInstalled },
  // It asks the network, and answers within 30 s.
  look: { service, method: "Look", read: readOffered, timeoutMs: 35_000 },
  // It gives a step at least every 10 s.
  refresh: { service, method: "Refresh", read: readRefresh, timeoutMs: 30_000 },
};

/** The errors of `appsService`, without the interface's name. */
export type AppsServiceError =
  | "Offline" | "SourceDown" | "BadSignature" | "UnknownSource" | "SourceOff" | "UnknownApp" | "InImage" | "NoCatalogue" | "NoRoom" | "BadRequest" | "NotAllowed" | "Failed";

const ERRORS: readonly AppsServiceError[] = [
  "Offline", "SourceDown", "BadSignature", "UnknownSource", "SourceOff", "UnknownApp", "InImage", "NoCatalogue", "NoRoom", "BadRequest", "NotAllowed", "Failed",
];

/** Which of the service's errors `error` names (a result's `error`); `Failed` for one not known. */
export function appsServiceError(error: string): AppsServiceError {
  return ERRORS.find((e) => error === `${PREFIX}.${e}`) ?? "Failed";
}

//
// The readers. Each throws at an answer without what the page promises.
//

type Fields = Record<string, unknown>;

function fieldsOf(v: unknown): Fields {
  if (typeof v !== "object" || v === null || Array.isArray(v)) throw new Error("not an object");
  return v as Fields;
}

function listOf<T>(v: unknown, read: (item: unknown) => T): T[] {
  if (!Array.isArray(v)) throw new Error("not a list");
  return v.map(read);
}

function textOf(v: unknown): string {
  if (typeof v !== "string") throw new Error("not a text");
  return v;
}

/** A whole number, 0 or more: a size, a time, a percentage. */
function countOf(v: unknown): number {
  if (!Number.isSafeInteger(v) || (v as number) < 0) throw new Error("not a whole number");
  return v as number;
}

function truthOf(v: unknown): boolean {
  if (typeof v !== "boolean") throw new Error("not a yes or no");
  return v;
}

/** `v` if it is one of `known`. */
function oneOf<T extends string>(v: unknown, known: readonly T[]): T | "not-known" {
  return known.find((k) => k === v) ?? "not-known";
}

/** The field or its reason. Both at once is no answer. Neither is `not-known`: a service older than
 *  this file has no word for a field it never heard of. */
function given<T, Reason extends string>(o: Fields, name: string, read: (v: unknown) => T, reasons: readonly Reason[]): Given<T, Reason> {
  if (o[name] !== undefined && o[`${name}_missing`] !== undefined) throw new Error("a value, and a reason for none");
  return o[name] === undefined
    ? { kind: "missing", reason: oneOf(o[`${name}_missing`], reasons) }
    : { kind: "value", value: read(o[name]) };
}

/** `given` for a text. The service never gives an empty one; if it does, that reads as none, so that
 *  one app without a name does not cost the person the whole list. */
function givenText<Reason extends string>(o: Fields, name: string, reasons: readonly Reason[]): Given<string, Reason> {
  return given(o[name] === "" ? { ...o, [name]: undefined } : o, name, textOf, reasons);
}

function readInstalled(answer: unknown): InstalledApps {
  const o = fieldsOf(answer);
  return {
    apps: listOf(o.apps, readApp),
    sharedDisk: given(o, "shared_disk", countOf, ["not-measured"]),
    sources: listOf(o.sources, readSource),
  };
}

function readApp(item: unknown): InstalledApp {
  const o = fieldsOf(item);
  const place = oneOf(o.place, ["account", "image"]);
  if (place === "not-known") throw new Error("not a place");
  return {
    id: textOf(o.id),
    name: givenText(o, "name", ["not-given"]),
    version: givenText(o, "version", ["not-given"]),
    source: textOf(o.source),
    commit: textOf(o.commit),
    disk: countOf(o.disk),
    place,
    isInImage: truthOf(o.in_image),
    isRunning: truthOf(o.running),
    hasUpdate: given(o, "update", truthOf, ["never-asked", "not-offered", "unknown-source", "source-off"]),
  };
}

function readSource(item: unknown): AppSource {
  const o = fieldsOf(item);
  return {
    name: textOf(o.name),
    title: textOf(o.title),
    isOurs: truthOf(o.ours),
    isOn: o.state === "on",
    catalogue: given(o, "catalogue", (v) => {
      const c = fieldsOf(v);
      return { path: textOf(c.path), askedAt: countOf(c.asked) };
    }, ["never-fetched"]),
  };
}

function readOffered(answer: unknown): OfferedApp {
  const o = fieldsOf(answer);
  return {
    id: textOf(o.id),
    source: textOf(o.source),
    name: givenText(o, "name", ["no-catalogue", "not-listed"]),
    developer: givenText(o, "developer", ["no-catalogue", "not-listed"]),
    commit: textOf(o.commit),
    download: countOf(o.download),
    disk: countOf(o.disk),
    brings: listOf(o.brings, readExtra),
    can: oneOf(o.can, ["yes", "AlreadyInstalled", "OtherSource", "Reserved", "NoRuntime"]),
  };
}

function readExtra(item: unknown): AppExtra {
  const o = fieldsOf(item);
  return {
    id: textOf(o.id),
    branch: textOf(o.branch),
    download: countOf(o.download),
    disk: countOf(o.disk),
    isPartial: o.partial === true,
  };
}

function readRefresh(answer: unknown): CatalogueRefresh {
  const o = fieldsOf(answer);
  const step = oneOf(o.step, ["waiting", "asking", "fetching", "done"]);
  switch (step) {
    case "fetching": {
      const percent = countOf(o.percent);
      if (percent > 100) throw new Error("not a percentage");
      return { step, percent };
    }
    case "done": return { step, hasChanged: truthOf(o.changed) };
    default: return { step };
  }
}
