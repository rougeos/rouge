// What `<OpenWithFiles>` is given and what it says (T2994). Opening and keeping the choice are two
// outcomes, and neither stands for the other.
import type { FileFailure, FilePath, OpenResult, SaveResult } from "@rouge-kit/apps";

export interface OpenWithFilesProps {
  /** One file, or several of one kind: absolute paths, 256 at most. */
  readonly paths: readonly FilePath[];
  /** The person chose an app: the dialog is gone, and the files are on their way. `onDone` follows,
   *  also if the component is taken away here. */
  readonly onChosen: (appId: string) => void;
  /** Once, with what it all came to. */
  readonly onDone: (outcome: OpenWithOutcome) => void;
}

/** What became of the choice that was to be kept. `unknown`: saving it failed in a way that says nothing. */
export type OpenWithKept = SaveResult | { readonly kind: "unknown" };

/** Why no dialog could be shown for the files. */
export type OpenWithFailure = FileFailure | { readonly kind: "refused"; readonly reason: "tooMany" } | { readonly kind: "unavailable" };

export type OpenWithOutcome =
  /** Cancel or Escape: nothing was opened and nothing kept. */
  | { readonly kind: "canceled" }
  /** The person chose. `opened` has one answer for each path, in their order. `kept` is there after
   *  Always Open, and `undefined` after Open Once. */
  | { readonly kind: "answered"; readonly appId: string; readonly opened: readonly OpenResult[]; readonly kept: OpenWithKept | undefined }
  /** No installed app lists the kind. No dialog was shown. */
  | { readonly kind: "noApp"; readonly fileKind: string }
  /** The files are not all of one kind. No dialog was shown. */
  | { readonly kind: "severalKinds" }
  /** A file could not be asked about. No dialog was shown. */
  | { readonly kind: "unopenable"; readonly result: OpenWithFailure };
