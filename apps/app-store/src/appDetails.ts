import type { ImageSource } from "@rouge-kit/react";
import type { OfferedFolder } from "@rouge-kit/system";
import type { Listing } from "./useMarket.ts";

/** A picture that a catalog lists for an app, with its size and what it shows. */
export interface AppPicture {
  readonly source: ImageSource;
  readonly width: number;
  readonly height: number;
  readonly caption?: string;
}

/** A version that the catalog lists: paragraphs and lines that begin with "- ". */
export interface AppRelease {
  readonly version: string;
  /** A calendar day, as YYYY-MM-DD. */
  readonly date: string;
  readonly notes: string;
}

/** What an app may do, in the words that the page has for it. */
export interface AppUses {
  /** The questions of its first start, by the system's names for them. */
  readonly asks: readonly string[];
  /** The folders that the question about files is about. Left out: all of them. */
  readonly folders?: readonly OfferedFolder[];
  /** What it has without a question: `network`, `sound` or `other`. */
  readonly has: readonly string[];
  /** The package's own lines, for the full list. */
  readonly requests: readonly string[];
}

/** What a catalog says of an app beyond its name, its summary and its description. */
export interface AppDetails {
  readonly pictures?: readonly AppPicture[];
  /** The newest first. */
  readonly releases?: readonly AppRelease[];
  readonly languages?: number;
  /** Of the runtimes and extensions that an install brings with it, in MB: none that the computer has. */
  readonly sharedSize?: number;
  /** Where it comes from, by the name that the source gives itself. */
  readonly source?: string;
  /** The day of the last hardware test at Flatport. */
  readonly testedOn?: string;
  readonly uses?: AppUses;
}

/** What the page says that an app may do. Undefined: the source did not say. */
export function usesOf(app: Listing): AppUses | undefined {
  const { details, requests } = app;
  if (details?.uses) return details.uses;
  if (!requests) return undefined;
  const folders = requests.flatMap((line): OfferedFolder[] => {
    if (line === "filesystems=home;") return [{ name: "files", level: "write" }];
    if (line === "filesystems=xdg-pictures:ro;") return [{ name: "xdg-pictures", level: "read" }];
    return [];
  });
  const has = [...new Set(requests.flatMap(line => {
    if (line === "shared=network;") return ["network"];
    if (line === "sockets=pulseaudio;") return ["sound"];
    return line.startsWith("[") ? ["other"] : [];
  }))];
  return { asks: folders.length ? ["files"] : [], folders, has, requests };
}
