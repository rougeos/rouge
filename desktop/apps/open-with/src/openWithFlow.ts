// What `<OpenWithFiles>` does (T2994), apart from React: what is asked about the files, and what follows
// the person's choice. The calls are @rouge-kit/apps's, given in so that a test stands in for them.
import type { appsForFiles, appsForKind, openFilesWith, saveDefaultApp, AppsResult, FilePath } from "@rouge-kit/apps";
import type { OpenWithFile } from "./openWith.ts";
import type { OpenWithFailure, OpenWithKept, OpenWithOutcome } from "./outcome.ts";

export interface OpenWithCalls {
  readonly appsForFiles: typeof appsForFiles;
  readonly appsForKind: typeof appsForKind;
  readonly openFilesWith: typeof openFilesWith;
  readonly saveDefaultApp: typeof saveDefaultApp;
}

/** The dialog to show. Its apps have no icons yet. */
export interface OpenWithQuestion {
  readonly kind: "ask";
  readonly fileKind: string;
  readonly asked: OpenWithFile;
}

type FileApps = Extract<AppsResult, { readonly kind: "apps" }>;

const unopenable = (result: OpenWithFailure): OpenWithOutcome => ({ kind: "unopenable", result });

const nameOf = (path: FilePath): string => {
  const text = typeof path === "string" ? path : Buffer.from(path).toString();
  return text.slice(text.lastIndexOf("/") + 1);
};

/** The dialog for these files, or why there is none. */
export async function readQuestion(paths: readonly FilePath[], calls: OpenWithCalls): Promise<OpenWithQuestion | OpenWithOutcome> {
  if (paths.length === 0) {
    return unopenable({ kind: "unavailable" });
  }
  let selection;
  try {
    selection = await calls.appsForFiles(paths);
  } catch {
    return unopenable({ kind: "unavailable" });
  }
  if (selection.kind === "tooMany") {
    return unopenable({ kind: "refused", reason: "tooMany" });
  }
  const files: FileApps[] = [];
  for (const file of selection.files) {
    if (file.kind !== "apps") {
      return unopenable(file);
    }
    files.push(file);
  }
  const first = files[0]!;
  const { fileKind } = first;
  if (files.some((file) => file.fileKind !== fileKind)) {
    return { kind: "severalKinds" };
  }
  const common = selection.common ?? [];
  if (common.length === 0) {
    return { kind: "noApp", fileKind };
  }
  // A default that is not every file's is nobody's.
  const isOneDefault = files.every((file) => file.defaultId === first.defaultId && file.defaultFrom === first.defaultFrom)
    && common.some((app) => app.id === first.defaultId);
  // The system's word for the kind; the kind itself where it has none.
  const kind = await calls.appsForKind(fileKind).catch(() => undefined);
  return {
    kind: "ask",
    fileKind,
    asked: {
      kind: "file",
      fileName: nameOf(paths[0]!),
      fileCount: paths.length,
      fileType: (kind?.kind === "apps" ? kind.name : undefined) ?? fileKind,
      suggested: common.map(({ id, name }) => ({ id, name, icon: undefined })),
      others: [],
      defaultId: isOneDefault ? first.defaultId : undefined,
      defaultFrom: isOneDefault ? first.defaultFrom : undefined,
      isDefaultGone: files.some((file) => file.reason === "savedAppUnavailable"),
      isUnreadable: files.some((file) => file.reason === "choicesUnreadable"),
    },
  };
}

/** What follows the person's choice. Call it in the press's own turn: the open takes the press. */
export async function openChosen(
  paths: readonly FilePath[], fileKind: string, appId: string, isAlways: boolean, calls: OpenWithCalls,
  onChosen: (appId: string) => void, onDone: (outcome: OpenWithOutcome) => void,
): Promise<void> {
  // The open is sent first, before anything is waited for. Keeping the choice goes beside it, and
  // neither outcome stands for the other.
  const opening = calls.openFilesWith(paths, appId).catch(() => undefined);
  const keeping: Promise<OpenWithKept | undefined> = isAlways
    ? calls.saveDefaultApp(fileKind, appId).catch(() => ({ kind: "unknown" as const }))
    : Promise.resolve(undefined);
  onChosen(appId);
  const [opened, kept] = await Promise.all([opening, keeping]);
  onDone(opened === undefined ? unopenable({ kind: "unavailable" }) : { kind: "answered", appId, opened, kept });
}
