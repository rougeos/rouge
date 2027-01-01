// What the Open With dialog is asked about (openWithDialog.tsx; T2658): a file, or a web page's link
// into an app (desktop/portal/docs/app-links.md). A system app asks about its own files (openWithFiles.tsx). An app's name and source are its own words.
import type { AppIconFile } from "@rouge-kit/system";

/** An app that the person can be offered. */
export interface OpenWithApp {
  readonly id: string;
  /** The app's own name; undefined where it has none that can be drawn: the id stands for it. */
  readonly name: string | undefined;
  readonly icon: AppIconFile | undefined;
}

/** One of the apps that declare a kind of link. Its source and id are always drawn. */
export interface OpenWithLinkApp extends OpenWithApp {
  readonly source: string;
  /** The answer may be this one. */
  readonly canOpen: boolean;
}

export interface OpenWithFile {
  readonly kind: "file";
  readonly fileName: string;
  /** How many files are asked about, all of one kind. With more than one, `fileName` is the first's. */
  readonly fileCount: number;
  /** The kind of file, as Files names it. */
  readonly fileType: string;
  /** The apps that say they open the kind. */
  readonly suggested: readonly OpenWithApp[];
  /** Every other app that takes files. */
  readonly others: readonly OpenWithApp[];
  /** The app that opens the kind now: it comes chosen. */
  readonly defaultId: string | undefined;
  /** Who chose the default. `onlyApp`: nobody, it is the only one until another is installed. */
  readonly defaultFrom: "person" | "system" | "onlyApp" | undefined;
  /** The app the person chose is not installed any more. */
  readonly isDefaultGone: boolean;
  /** The kept choice cannot be read: nothing is saved over it. */
  readonly isUnreadable: boolean;
}

export interface OpenWithLink {
  readonly kind: "link";
  /** The name of the browser that asks. */
  readonly browser: string;
  /** The kind of link, without its colon. */
  readonly scheme: string;
  /** Every app that declares the kind; one or more. */
  readonly apps: readonly OpenWithLinkApp[];
  /** A yes will be remembered. False: where the answers are kept is full, and nothing says that it will. */
  readonly isKept: boolean;
}

export type OpenWithAsked = OpenWithFile | OpenWithLink;
