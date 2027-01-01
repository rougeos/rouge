import { useContext, useLayoutEffect, useState } from "react";
import { addWindowSignalListener, controller, SurfaceContext } from "@rouge-kit/react";
import {
  answers, answersService, appsService, callService, cleaned, current, folderAccessWords, folderSaveWords,
  foldersBuildGets, followService, isClosed, isEveryFolder, isolated, watch,
  type AnswersService, type AnswerState, type AppAnswers, type AppJobs, type AskedFolder, type FolderSave,
  type GrantedFolder, type InstalledAccess, type InstalledApp, type InstalledFolder,
} from "@rouge-kit/system";

//
// Types.
//

type Permission = "reauthentication" | "microphone";
type IdentityState = AnswerState | "pending" | "unavailable";
type MicrophoneState = "yes" | "no";

interface Row<State> {
  readonly id: string;
  readonly name: string;
  readonly state: State;
}

/** What to allow: what the installed build asks for, or nothing. */
export type FolderChoice = "requested" | "none";

/** `previous`: every folder, from an older yes, where the build asks for less. It can be kept, and is
 *  not offered again once changed. `partial`: less than the build asks for. */
type FileState = FolderChoice | "previous" | "partial" | "pending" | "unavailable";

export interface FilePermission extends Row<FileState> {
  /** What the installed build asks for. Left out: all folders, also where that is not known. */
  readonly requested: readonly AskedFolder[] | undefined;
  /** False where the system couldn't say what the build asks for: there is nothing to narrow to. */
  readonly isScopeKnown: boolean;
  /** What the build asks for and the person has no such folder. */
  readonly missing: readonly AskedFolder[];
  /** What the app can use, where `partial`. */
  readonly allowed: readonly GrantedFolder[] | undefined;
}

interface FileRow {
  readonly row: FilePermission;
  /** The words of the one Save that leaves this choice. */
  readonly words: (choice: FolderChoice) => FolderSave;
}

interface AppRows {
  readonly files: FileRow | undefined;
  readonly identity: Row<IdentityState> | undefined;
  readonly microphone: Row<MicrophoneState> | undefined;
  readonly isIncomplete: boolean;
  readonly shouldRetry: boolean;
}

export interface AppPermissionsController {
  readonly status: "loading" | "unavailable" | "ready";
  readonly files: {
    readonly apps: readonly FilePermission[];
    readonly set: (id: string, choice: FolderChoice) => void;
  };
  readonly identity: readonly Row<IdentityState>[];
  readonly microphone: readonly Row<MicrophoneState>[];
  readonly isIncomplete: boolean;
  readonly saving: { readonly id: string; readonly word: Permission | "files" } | undefined;
  readonly problem: "changed" | "refused" | "unknown" | undefined;
  readonly set: (id: string, word: Permission, isAllowed: boolean) => void;
  readonly refresh: () => void;
}

//
// Controller.
//

const FIRST_RETRY_MS = 1_000;

const readers = {
  answers,
  read: answersService.read,
  list: (signal: AbortSignal) => callService(appsService.list, {}, { signal }),
  access: (id: string, signal: AbortSignal) => callService(appsService.access, { id }, { signal }),
  follow: (signal: AbortSignal, onProgress: (jobs: AppJobs) => void) => followService(appsService.watch, {}, { signal, onProgress }),
};

const loading: AppPermissionsController = {
  status: "loading", files: { apps: [], set: () => {} }, identity: [], microphone: [], isIncomplete: false,
  saving: undefined, problem: undefined, set: () => {}, refresh: () => {},
};

function answer(app: AppAnswers | undefined, word: Permission) {
  return app?.words.find(entry => entry.word === word)?.state;
}

function sameBuild(app: InstalledApp, other: Pick<InstalledApp, "id" | "place" | "source" | "commit">) {
  return app.id === other.id && app.place === other.place && app.source === other.source && app.commit === other.commit;
}

/** Whether a yes to all folders is no more than what the build asks: to see and change all of them.
 *  Told by Kit's words, so that no folder's name is read here. */
export function isAllToChange(requested: readonly AskedFolder[] | undefined): boolean {
  return isEveryFolder(requested) &&
    String(folderAccessWords(requested).sentence) === String(folderAccessWords(undefined).sentence);
}

function fileState(
  saved: AppAnswers, access: InstalledAccess, requested: readonly InstalledFolder[] | undefined, isScopeKnown: boolean,
): Pick<FilePermission, "state" | "allowed"> {
  const has = foldersBuildGets(saved, access);
  if (has.kind !== "given") {
    return { state: has.kind === "none" ? "none" : "unavailable", allowed: undefined };
  }
  if (has.gets === undefined) {
    return { state: isScopeKnown && isAllToChange(requested) ? "requested" : "previous", allowed: undefined };
  }
  const gets = has.gets;
  const isAll = requested?.every(asked =>
    gets.some(one => one.name === asked.name && (one.level === "write" || asked.level === "read")));
  return isAll ? { state: "requested", allowed: undefined } : { state: "partial", allowed: gets };
}

async function rowsFor(
  source: typeof readers, app: InstalledApp, saved: AppAnswers | undefined, revision: number, signal: AbortSignal,
): Promise<AppRows> {
  const { id } = app;
  const label = app.name.kind === "value" ? cleaned(app.name.value).trim() : "";
  const name = label && label !== id ? isolated(Array.from(label).slice(0, 100).join("")) : id;
  const result = await source.access(id, signal);
  let shouldRetry = isClosed(result);
  const access = result.kind === "done" && sameBuild(app, result.value) ? result.value : undefined;
  const declares = access?.asks.kind === "value" ? access.asks.value.includes("reauthentication") : undefined;
  const isFirstStart = access?.isFirstStart.kind === "value" ? access.isFirstStart.value : undefined;
  const hasInstallation = app.place !== "account" || app.installation.kind === "value";

  // The system asks about recording on first use, independently of the launch questions.
  // A fresh installation can still have its predecessor's answers until it starts.
  const recording = answer(saved, "microphone");
  const hasRecordingAnswer = recording === "yes" || recording === "no";
  const microphone: Row<MicrophoneState> | undefined = hasRecordingAnswer && isFirstStart === false && hasInstallation
    ? { id, name, state: recording } : undefined;

  // The list omits apps without saved answers. Read such a one explicitly, once, so that an older
  // service that doesn't know a word cannot be mistaken for an unanswered choice.
  let own: Promise<AppAnswers | undefined> | undefined;
  function answersOf() {
    own ??= (async () => {
      if (saved || signal.aborted) return saved;
      const result = await source.read(id, { signal });
      // AnswersService flattens both kinds of closed call into notRead.
      shouldRetry ||= result.kind === "notRead" && (result.reason === "closed" || result.reason === "noConnection");
      return result.kind === "read" && result.revision === revision ? result.apps.find(entry => entry.id === id) : undefined;
    })();
    return own;
  }

  let files: FileRow | undefined;
  // The service lists `files` only where the first start asks about folders.
  if (access?.asks.kind === "value" && access.asks.value.includes("files")) {
    const folders = access.folders;
    const isScopeKnown = folders !== "not-known";
    const requested = folders === "not-known" ? undefined : folders;
    const row: FilePermission = {
      id, name, requested, isScopeKnown, state: isFirstStart ? "pending" : "unavailable", allowed: undefined,
      missing: requested?.filter(folder => folder.isMissing) ?? [],
    };
    const kept = isFirstStart === false && hasInstallation ? await answersOf() : undefined;
    files = kept ? {
      row: { ...row, ...fileState(kept, access, requested, isScopeKnown) },
      words: choice => folderSaveWords(kept,
        choice === "none" ? { kind: "none" } : { kind: "given", folders: requested }, folders),
    } : { row: isFirstStart && hasInstallation ? row : { ...row, state: "unavailable" }, words: () => [] };
  }

  let state = answer(saved, "reauthentication");
  let identity: Row<IdentityState> | undefined;
  if (declares || state === "yes" || state === "no") {
    if (declares === undefined || isFirstStart === undefined) {
      identity = { id, name, state: "unavailable" };
    } else if (isFirstStart) {
      if (declares) {
        identity = { id, name, state: "pending" };
      }
    } else {
      state = answer(await answersOf(), "reauthentication");
      identity = { id, name, state: hasInstallation && state ? state : "unavailable" };
    }
  }
  const isIncomplete = declares === undefined || identity?.state === "unavailable" || files?.row.state === "unavailable" ||
    (hasRecordingAnswer && (isFirstStart === undefined || !hasInstallation));
  return { files, identity, microphone, isIncomplete, shouldRetry };
}

export const useAppPermissions = controller(function useAppPermissions(
  writer: Pick<AnswersService, "save">, source: typeof readers = readers,
): AppPermissionsController {
  const surface = useContext(SurfaceContext);
  const [page, setPage] = useState(loading);

  useLayoutEffect(() => {
    let stream: AbortController | undefined;
    let request = new AbortController();
    let retry: ReturnType<typeof setTimeout> | undefined;
    let shown = loading;
    let problem: AppPermissionsController["problem"];
    let isRefreshing = false;
    let hasChanged = false;
    let isWriting = false;

    function show(next: AppPermissionsController) {
      shown = next;
      setPage(next);
    }

    function cancelRequest() {
      clearTimeout(retry);
      request.abort();
    }

    function replaceRequest() {
      cancelRequest();
      request = new AbortController();
      return request.signal;
    }

    function afterPause(delay: number, read: (nextDelay: number) => void) {
      retry = setTimeout(() => read(Math.min(delay * 2, 30_000)), delay);
    }

    function unavailable(waitFor?: "answers" | "list" | "watch", delay = FIRST_RETRY_MS, shouldRefresh = false) {
      cancelRequest();
      if (!waitFor || waitFor === "watch") {
        stream?.abort();
        stream = undefined;
      }
      isRefreshing = false;
      if (waitFor === "list") afterPause(delay, next => load(false, next));
      if (waitFor === "watch") afterPause(delay, next => follow(shouldRefresh, next));
      const failure: AppPermissionsController = {
        ...loading, status: "unavailable", problem,
        refresh: () => { if (shown === failure) refresh(); },
      };
      show(failure);
    }

    async function load(shouldRefresh: boolean, delay = FIRST_RETRY_MS) {
      const signal = replaceRequest();
      show({ ...loading, problem });
      isRefreshing = shouldRefresh;
      try {
        if (shouldRefresh) {
          const { isCurrent } = await source.answers.refresh();
          if (signal.aborted) return;
          isRefreshing = false;
          if (!isCurrent) return unavailable("answers");
        }
        // Kit owns answers.list and will tell us when it recovers. Keep the apps
        // Watch alive so the next reading can rebuild the page without polling.
        const reading = current(source.answers.list);
        if (reading.kind !== "value") return unavailable("answers");
        const list = await source.list(signal);
        if (signal.aborted) return;
        if (isClosed(list)) return unavailable("list", delay);
        if (list.kind !== "done" || list.value.imageApps !== "known") return unavailable();
        const apps = list.value.apps;
        const installed = new Map(apps.map(app => [app.id, app]));
        if (installed.size !== apps.length || apps.some(app => !app.id || cleaned(app.id) !== app.id)) return unavailable();
        const { revision } = reading.value;
        const saved = new Map(reading.value.apps.map(app => [app.id, app]));
        const rows: AppRows[] = [];
        // Retry only interrupted apps, keeping the other choices usable. A change
        // to either source retires the whole scan, including any pending retry.
        async function scan(delay: number) {
          const queue = apps.entries();
          async function readNext() {
            for (const [index, app] of queue) {
              if (signal.aborted) return;
              if (rows[index] && !rows[index].shouldRetry) continue;
              rows[index] = await rowsFor(source, app, saved.get(app.id), revision, signal);
            }
          }
          try {
            await Promise.all(Array.from({ length: Math.min(4, apps.length) }, readNext));
          } catch {
            if (!signal.aborted) unavailable();
            return;
          }
          if (signal.aborted) return;

          const ready: AppPermissionsController = {
            status: "ready",
            files: {
              apps: rows.flatMap(app => app.files ? [app.files.row] : []),
              set: (id, choice) => {
                if (signal.aborted || shown !== ready) return;
                const files = rows.find(app => app.files?.row.id === id)?.files;
                if (!files || files.row.state === "pending" || files.row.state === "unavailable") return;
                if (files.row.state === choice || (choice === "requested" && !files.row.isScopeKnown)) return;
                void save(ready, installed.get(id)!, "files", files.words(choice), revision);
              },
            },
            identity: rows.map(app => app.identity).filter(row => row !== undefined),
            microphone: rows.map(app => app.microphone).filter(row => row !== undefined),
            isIncomplete: rows.some(app => app.isIncomplete),
            saving: undefined, problem,
            refresh: () => { if (shown === ready) refresh(); },
            set: (id, word, isAllowed) => {
              if (signal.aborted || shown !== ready) return;
              const choices = word === "reauthentication" ? ready.identity : word === "microphone" ? ready.microphone : [];
              const row = choices.find(row => row.id === id);
              if (!row || row.state === "pending" || row.state === "unavailable") return;
              if (row.state === (isAllowed ? "yes" : "no")) return;
              void save(ready, installed.get(id)!, word, [{ word, yes: isAllowed }], revision);
            },
          };
          if (rows.some(app => app.shouldRetry)) afterPause(delay, scan);
          show(ready);
        }
        await scan(FIRST_RETRY_MS);
      } catch {
        if (!signal.aborted) unavailable();
      }
    }

    async function save(
      ready: AppPermissionsController, app: InstalledApp, word: Permission | "files", changes: FolderSave, revision: number,
    ) {
      const signal = replaceRequest();
      hasChanged = false;
      problem = undefined;
      show({ ...ready, saving: { id: app.id, word }, problem, refresh: loading.refresh });
      try {
        // A new copy can have the same id and commit. Check the installation too.
        const list = await source.list(signal);
        if (signal.aborted) return;
        if (list.kind !== "done" || list.value.imageApps !== "known") {
          problem = "refused";
          return unavailable(isClosed(list) ? "list" : undefined);
        }
        const copies = list.value.apps.filter(entry => entry.id === app.id);
        const copy = copies[0];
        if (hasChanged || copies.length !== 1 || !sameBuild(app, copy) || (app.installation.kind === "value" &&
          (copy.installation.kind !== "value" || copy.installation.value !== app.installation.value))) {
          problem = "changed";
        } else {
          isWriting = true;
          const result = await writer.save(app.id, changes, { revision, signal });
          if (signal.aborted) return;
          isWriting = false;
          if (result.kind === "notKnown") {
            problem = "unknown";
            // What the app can use is read again at once, and said under the warning.
            if (word === "files") return void load(true);
            return unavailable(current(source.answers.list).kind === "unknown" ? "answers" : undefined);
          }
          if (result.kind === "refused") {
            problem = result.reason === "changed" ? "changed" : "refused";
            if (result.reason === "unknownWord" || result.reason === "noService") return unavailable();
          }
        }
        // Even a kept reply can have been overtaken by a removal or another window.
        void load(true);
      } catch {
        if (!signal.aborted) {
          problem = isWriting ? "unknown" : "refused";
          isWriting = false;
          unavailable();
        }
      }
    }

    function changed(shouldRefresh: boolean) {
      if (!stream) return;
      if (shown.saving) hasChanged = true;
      else if (!isRefreshing) void load(shouldRefresh);
    }

    function refresh() {
      problem = undefined;
      if (stream) return changed(true);
      follow(true);
    }

    function follow(shouldRefresh: boolean, delay = FIRST_RETRY_MS) {
      clearTimeout(retry);
      const watching = new AbortController();
      stream = watching;
      isRefreshing = true;
      show({ ...loading, problem });
      let finished: Set<string> | undefined;
      void source.follow(watching.signal, ({ jobs }) => {
        if (watching.signal.aborted) return;
        const next = new Set(jobs.filter(job => job.step === "done" && job.hasChanged).map(job => job.job));
        const isFirst = !finished;
        const isNew = isFirst || [...next].some(job => !finished?.has(job));
        if (isFirst) isRefreshing = false;
        finished = next;
        if (isNew) changed(!isFirst || shouldRefresh);
      }).then(result => {
        if (watching.signal.aborted) return;
        if (shown.saving) problem = isWriting ? "unknown" : "refused";
        // A reconnect reuses Kit's watched list, except when a write or an
        // explicit refresh still needs a fresh reading.
        const needsReading = isWriting || (finished ? isRefreshing : shouldRefresh);
        isWriting = false;
        unavailable(isClosed(result) ? "watch" : undefined, finished ? FIRST_RETRY_MS : delay, needsReading);
      });
    }

    const stop = watch(source.answers.list, () => changed(false));
    const unfocus = surface && addWindowSignalListener(({ kind }) => {
      if (kind === "focus" && !shown.saving) refresh();
    }, surface);
    refresh();
    return () => {
      shown = loading;
      unfocus?.();
      stop();
      cancelRequest();
      stream?.abort();
    };
  }, [writer, source, surface]);
  return page;
});
