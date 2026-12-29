import { useContext, useLayoutEffect, useState } from "react";
import { addWindowSignalListener, controller, SurfaceContext } from "@rouge-kit/react";
import {
  answers, answersService, appsService, callService, cleaned, current, followService, isolated, watch,
  type AnswersService, type AnswerState, type AppAnswers, type AppJobs, type InstalledApp,
} from "@rouge-kit/system";

//
// Types.
//

interface Row {
  readonly id: string;
  readonly name: string;
  readonly state: AnswerState | "pending" | "unavailable";
}

export interface IdentityChecksController {
  readonly status: "loading" | "unavailable" | "ready";
  readonly rows: readonly Row[];
  readonly saving: string | undefined;
  readonly problem: "changed" | "refused" | "unknown" | undefined;
  readonly set: (id: string, isAllowed: boolean) => void;
  readonly refresh: () => void;
}

//
// Controller.
//

const word = "reauthentication";
const readers = {
  answers,
  read: answersService.read,
  list: (signal: AbortSignal) => callService(appsService.list, {}, { signal }),
  access: (id: string, signal: AbortSignal) => callService(appsService.access, { id }, { signal }),
  follow: (signal: AbortSignal, onProgress: (jobs: AppJobs) => void) => followService(appsService.watch, {}, { signal, onProgress }),
};

const loading: IdentityChecksController = {
  status: "loading", rows: [], saving: undefined, problem: undefined, set: () => {}, refresh: () => {},
};

function answer(app: AppAnswers | undefined) {
  return app?.words.find(entry => entry.word === word)?.state;
}

function sameBuild(app: InstalledApp, other: Pick<InstalledApp, "id" | "place" | "source" | "commit">) {
  return app.id === other.id && app.place === other.place && app.source === other.source && app.commit === other.commit;
}

async function rowFor(
  source: typeof readers, app: InstalledApp, saved: AppAnswers | undefined, revision: number, signal: AbortSignal,
): Promise<Row | undefined> {
  const { id } = app;
  const label = app.name.kind === "value" ? cleaned(app.name.value).trim() : "";
  const name = label && label !== id ? isolated(Array.from(label).slice(0, 100).join("")) : id;
  const result = await source.access(id, signal);
  const access = result.kind === "done" && sameBuild(app, result.value) ? result.value : undefined;
  const declares = access?.asks.kind === "value" ? access.asks.value.includes(word) : undefined;
  let state = answer(saved);
  if (!declares && state !== "yes" && state !== "no") {
    if (declares === undefined) throw new Error("Unknown app permissions");
    return undefined;
  }
  if (declares === undefined || access?.isFirstStart.kind !== "value") return { id, name, state: "unavailable" };
  if (declares && access.isFirstStart.value) return { id, name, state: "pending" };

  // The list omits apps without saved answers. Read this one explicitly so an older
  // service that doesn't know the word cannot be mistaken for an unanswered choice.
  if (!saved && !signal.aborted) {
    const result = await source.read(id, { signal });
    if (result.kind === "read" && result.revision === revision) state = answer(result.apps.find(entry => entry.id === id));
  }
  if (app.place === "account" && app.installation.kind !== "value") state = undefined;
  return { id, name, state: state ?? "unavailable" };
}

export const useIdentityChecks = controller(function useIdentityChecks(
  writer: Pick<AnswersService, "save">, source: typeof readers = readers,
): IdentityChecksController {
  const surface = useContext(SurfaceContext);
  const [page, setPage] = useState(loading);

  useLayoutEffect(() => {
    let stream: AbortController | undefined;
    let request = new AbortController();
    let shown = loading;
    let problem: IdentityChecksController["problem"];
    let isRefreshing = false;
    let hasChanged = false;

    function show(next: IdentityChecksController) {
      shown = next;
      setPage(next);
    }

    function unavailable() {
      request.abort();
      stream?.abort();
      stream = undefined;
      isRefreshing = false;
      const failure: IdentityChecksController = {
        ...loading, status: "unavailable", problem,
        refresh: () => { if (shown === failure) refresh(); },
      };
      show(failure);
    }

    async function load(shouldRefresh: boolean) {
      request.abort();
      request = new AbortController();
      const { signal } = request;
      show({ ...loading, problem });
      isRefreshing = shouldRefresh;
      try {
        if (shouldRefresh) {
          const { isCurrent } = await source.answers.refresh();
          if (signal.aborted) return;
          isRefreshing = false;
          if (!isCurrent) return unavailable();
        }
        const reading = current(source.answers.list);
        if (reading.kind !== "value") return unavailable();
        const list = await source.list(signal);
        if (signal.aborted) return;
        if (list.kind !== "done" || list.value.imageApps !== "known") return unavailable();
        const apps = list.value.apps;
        const installed = new Map(apps.map(app => [app.id, app]));
        if (installed.size !== apps.length || apps.some(app => !app.id || cleaned(app.id) !== app.id)) return unavailable();
        const { revision } = reading.value;
        const saved = new Map(reading.value.apps.map(app => [app.id, app]));
        const rows: (Row | undefined)[] = [];
        // One Access per installed app. Bound concurrent requests and keep List order.
        const queue = apps.entries();
        async function readNext() {
          for (const [index, app] of queue) {
            if (signal.aborted) return;
            rows[index] = await rowFor(source, app, saved.get(app.id), revision, signal);
          }
        }
        await Promise.all(Array.from({ length: Math.min(4, apps.length) }, readNext));
        if (signal.aborted) return;

        const ready: IdentityChecksController = {
          status: "ready", rows: rows.filter(row => row !== undefined), saving: undefined, problem,
          refresh: () => { if (shown === ready) refresh(); },
          set: (id, isAllowed) => {
            if (signal.aborted || shown !== ready) return;
            const row = ready.rows.find(row => row.id === id);
            if (!row || row.state === "pending" || row.state === "unavailable") return;
            if (row.state === (isAllowed ? "yes" : "no")) return;
            void save(ready, installed.get(id)!, isAllowed, revision, signal);
          },
        };
        show(ready);
      } catch {
        if (!signal.aborted) unavailable();
      }
    }

    async function save(ready: IdentityChecksController, app: InstalledApp, isAllowed: boolean, revision: number, signal: AbortSignal) {
      hasChanged = false;
      problem = undefined;
      show({ ...ready, saving: app.id, problem, refresh: loading.refresh });
      try {
        // A new copy can have the same id and commit. Check the installation too.
        const list = await source.list(signal);
        if (signal.aborted) return;
        if (list.kind !== "done" || list.value.imageApps !== "known") return unavailable();
        const copies = list.value.apps.filter(entry => entry.id === app.id);
        const copy = copies[0];
        if (hasChanged || copies.length !== 1 || !sameBuild(app, copy) || (app.installation.kind === "value" &&
          (copy.installation.kind !== "value" || copy.installation.value !== app.installation.value))) {
          problem = "changed";
        } else {
          const result = await writer.save(app.id, [{ word, yes: isAllowed }], { revision, signal });
          if (signal.aborted) return;
          if (result.kind === "notKnown") {
            problem = "unknown";
            return unavailable();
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
          problem = "unknown";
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
      const watching = new AbortController();
      stream = watching;
      isRefreshing = true;
      show(loading);
      let finished: Set<string> | undefined;
      void source.follow(watching.signal, ({ jobs }) => {
        if (watching.signal.aborted) return;
        const next = new Set(jobs.filter(job => job.step === "done" && job.hasChanged).map(job => job.job));
        const isNew = !finished || [...next].some(job => !finished?.has(job));
        if (!finished) isRefreshing = false;
        finished = next;
        if (isNew) changed(true);
      }).then(() => {
        if (watching.signal.aborted) return;
        if (shown.saving) problem = "unknown";
        unavailable();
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
      stream?.abort();
      request.abort();
    };
  }, [writer, source, surface]);
  return page;
});
