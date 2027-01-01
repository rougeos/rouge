// The list follows changes to every environment. The image choices are
// separate and need one read per visit or explicit retry (T2726).
import { useContext, useLayoutEffect, useState } from "react";
import { addWindowSignalListener, controller, SurfaceContext } from "@rouge-kit/react";
import { current, watch } from "@rouge-kit/system";
import {
  developmentEnvironments,
  developmentEnvironmentsService,
  type DevelopmentEnvironment,
  type DevelopmentEnvironmentsService,
  type EnvironmentChange,
  type EnvironmentColor,
  type EnvironmentImage,
  type EnvironmentRefusal,
} from "@rouge-kit/system/environments";

//
// Types.
//

type Status = "loading" | "ready" | "refused" | "unavailable" | "failed";
type Writer = Pick<DevelopmentEnvironmentsService, "create" | "rename" | "setColor" | "setFolders" | "fetch" | "stop" | "remove">;

export interface SettingsEnvironment extends DevelopmentEnvironment {
  /** What runs there has other folders than are set. Where the list does not say so (before T3015),
   *  it is known only from the answer to a change made on this visit. */
  readonly isRestartNeeded: boolean;
}

/** The last removal asked for: under way, done, refused, or with its answer lost. */
export interface EnvironmentRemoveRequest {
  readonly environment: string;
  readonly state: "removing" | "removed" | "failed" | "unconfirmed";
}

/** The last press on an environment's Stop button. */
export interface EnvironmentStopRequest {
  readonly environment: string;
  readonly state: "stopping" | "stopped" | "failed";
}

export interface EnvironmentsController {
  readonly status: Status;
  readonly imagesStatus: Status | "unsupported";
  readonly environments: readonly SettingsEnvironment[];
  readonly images: readonly EnvironmentImage[];
  readonly isSaving: boolean;
  readonly problem: EnvironmentRefusal["reason"] | "changed" | "notKnown" | "download" | undefined;
  readonly refusedFolder: string | undefined;
  readonly stopRequest: EnvironmentStopRequest | undefined;
  readonly removeRequest: EnvironmentRemoveRequest | undefined;
  readonly create: (
    name: string,
    image: string,
    folders: readonly string[],
  ) => Promise<string | undefined>;
  readonly rename: (before: DevelopmentEnvironment, name: string) => Promise<boolean>;
  readonly setColor: (before: DevelopmentEnvironment, color: EnvironmentColor) => void;
  readonly setFolders: (before: DevelopmentEnvironment, folders: readonly string[]) => void;
  /** Ends what runs in an environment. The next use starts it with its folders as they are set. */
  readonly stop: (environment: string) => void;
  /** Stops an environment and deletes it; its folders stay. Gives whether it is gone. */
  readonly remove: (environment: string) => Promise<boolean>;
  readonly refresh: () => void;
  /** Downloads an environment's software, after a failure or while it is held back. One call a
   *  press: the list says how it goes. */
  readonly download: (environment: string) => void;
  readonly clearProblem: () => void;
}

//
// Controller.
//

const readers = {
  environments: developmentEnvironments,
  images: developmentEnvironmentsService.images,
};

const loading: EnvironmentsController = {
  status: "loading",
  imagesStatus: "loading",
  environments: [],
  images: [],
  isSaving: false,
  problem: undefined,
  refusedFolder: undefined,
  stopRequest: undefined,
  removeRequest: undefined,
  create: async () => undefined,
  rename: async () => false,
  setColor: () => {},
  setFolders: () => {},
  stop: () => {},
  remove: async () => false,
  refresh: () => {},
  download: () => {},
  clearProblem: () => {},
};

export const useEnvironments = controller(function useEnvironments(
  writer: Writer,
  source: typeof readers = readers,
): EnvironmentsController {
  const surface = useContext(SurfaceContext);
  const [page, setPage] = useState(loading);

  useLayoutEffect(() => {
    let isClosed = false;
    let reading = 0;
    let scan: AbortController | undefined;
    // Those whose folder change was answered with a restart, while they run. For a system whose list
    // does not say which need one (before T3015).
    let answered: readonly string[] = [];
    // The same handlers can be called several times before the next render.
    let live: EnvironmentsController = {
      ...loading,
      create: async (name, image, folders) => {
        const canCreate =
          live.imagesStatus === "ready" && live.images.some((one) => one.id === image);
        const result = await save(canCreate, () => writer.create(name, folders, { image }));
        return result?.environment;
      },
      rename: async (before, name) =>
        !!(await save(matches(before), () => writer.rename(before.id, name))),
      setColor: (before, color) => {
        const canSet = live.imagesStatus === "ready" && matches(before);
        void save(canSet, () => writer.setColor(before.id, color));
      },
      setFolders: (before, folders) => {
        void save(matches(before), () => writer.setFolders(before.id, folders), before.id);
      },
      download: (environment) => {
        const setup = live.environments.find((one) => one.id === environment)?.setup;
        // One that downloads or is there already has nothing to ask for.
        if (setup?.kind !== "failed" && setup?.kind !== "waiting") {
          return;
        }
        void save(true, async () => {
          const result = await writer.fetch(environment);
          // The other refusals speak of a change that was not saved.
          return result.kind === "refused" && (result.reason === "failed" || result.reason === "other" || result.reason === "notSent")
            ? { kind: "download" as const }
            : result;
        });
      },
      stop: async (environment) => {
        if (isClosed || live.isSaving || live.status !== "ready") {
          return;
        }
        show({
          isSaving: true,
          problem: undefined,
          refusedFolder: undefined,
          stopRequest: { environment, state: "stopping" },
        });
        const result = await writer.stop(environment).catch(() => ({ kind: "notKnown" }) as const);
        if (isClosed) {
          return;
        }
        if (result.kind === "done") {
          answered = answered.filter((id) => id !== environment);
        }
        await refreshList();
        const state = result.kind === "done" ? "stopped" : "failed";
        show({ isSaving: false, stopRequest: { environment, state } });
      },
      remove: async (environment) => {
        if (isClosed || live.isSaving || live.status !== "ready") {
          return false;
        }
        show({
          isSaving: true,
          problem: undefined,
          refusedFolder: undefined,
          stopRequest: undefined,
          removeRequest: { environment, state: "removing" },
        });
        const result = await writer.remove(environment).catch(() => ({ kind: "notKnown" }) as const);
        if (isClosed) {
          return false;
        }
        await refreshList();
        const reason = result.kind === "refused" ? result.reason : undefined;
        // With no answer, only a list that was read and lacks it says that it is gone.
        const isRemoved =
          result.kind === "done" ||
          reason === "noEnvironment" ||
          (result.kind === "notKnown" &&
            live.status === "ready" &&
            !live.environments.some((one) => one.id === environment));
        const problem = reason === "notAllowed" || reason === "unsupported" ? reason : undefined;
        show({
          isSaving: false,
          problem,
          removeRequest:
            // Kept once it is gone, so that its page gives way to the list and says nothing else.
            problem
              ? undefined
              : {
                  environment,
                  state: isRemoved ? "removed" : result.kind === "notKnown" ? "unconfirmed" : "failed",
                },
        });
        return isRemoved;
      },
      refresh: () => {
        if (!isClosed && !live.isSaving) {
          void readImages();
          void refreshList();
        }
      },
      clearProblem: () => {
        const removeRequest =
          live.removeRequest?.state === "removing" ? live.removeRequest : undefined;
        if (
          live.problem ||
          live.removeRequest !== removeRequest ||
          (live.stopRequest && live.stopRequest.state !== "stopping")
        ) {
          show({
            problem: undefined,
            refusedFolder: undefined,
            stopRequest: live.stopRequest?.state === "stopping" ? live.stopRequest : undefined,
            removeRequest,
          });
        }
      },
    };

    function show(changes: Partial<EnvironmentsController>) {
      if (!isClosed) {
        live = { ...live, ...changes };
        setPage(live);
      }
    }

    // A dialog or folder picker may have stayed open across a change.
    // Download progress and session counts do not invalidate an edit.
    function matches(before: DevelopmentEnvironment) {
      const now = live.environments.find((one) => one.id === before.id);
      return (
        !!now &&
        now.name === before.name &&
        now.color === before.color &&
        now.folders.length === before.folders.length &&
        now.folders.every((folder, index) => folder === before.folders[index])
      );
    }

    // The list's word alone where it gives one (T3040).
    function restartsOf(environments: readonly DevelopmentEnvironment[]): SettingsEnvironment[] {
      return environments.map((one) => ({
        ...one,
        isRestartNeeded: one.isRestartNeeded ?? answered.includes(one.id),
      }));
    }

    function updateList() {
      const list = current(source.environments.list);
      if (list.kind === "noService") {
        show({ status: "unavailable", environments: [] });
      } else if (list.kind === "unknown") {
        show({ status: "failed" });
      } else if (list.value.kind === "refused") {
        show({ status: "refused", environments: [] });
      } else {
        const { environments } = list.value;
        const isRunning = (id: string) =>
          environments.some((one) => one.id === id && one.state === "running");
        answered = answered.filter(isRunning);
        // One that runs again is no longer said to be stopped.
        const request = live.stopRequest;
        show({
          status: "ready",
          environments: restartsOf(environments),
          stopRequest:
            request?.state === "stopped" && isRunning(request.environment) ? undefined : request,
        });
      }
    }

    async function refreshList() {
      const request = ++reading;
      const result = await source.environments.refresh().catch(() => undefined);
      if (request !== reading || isClosed) {
        return;
      }
      if (!result?.isCurrent) {
        show({ status: "failed" });
      } else {
        updateList();
      }
    }

    async function readImages() {
      scan?.abort();
      scan = new AbortController();
      const { signal } = scan;
      show({ imagesStatus: "loading" });
      const result = await source.images({ signal }).catch(() => undefined);
      if (signal.aborted) {
        return;
      }
      switch (result?.kind) {
        case "read":
          show({ imagesStatus: "ready", images: result.images });
          break;
        case "refused":
        case "unsupported":
          show({ imagesStatus: result.kind, images: [] });
          break;
        case "noService":
          show({ imagesStatus: "unavailable", images: [] });
          break;
        default:
          show({ imagesStatus: "failed", images: [] });
      }
    }

    async function save<Done extends object>(
      isCurrent: boolean,
      send: () => Promise<EnvironmentChange<Done> | { readonly kind: "download" }>,
      foldersOf?: string,
    ) {
      if (isClosed || live.isSaving || live.status !== "ready") {
        return;
      }
      if (!isCurrent) {
        show({ problem: "changed", refusedFolder: undefined });
        return;
      }
      show({ isSaving: true, problem: undefined, refusedFolder: undefined, stopRequest: undefined, removeRequest: undefined });
      const result = await send().catch(() => ({ kind: "notKnown" }) as const);
      if (isClosed) {
        return;
      }
      if (result.kind === "refused") {
        show({
          problem: result.reason,
          refusedFolder: result.reason === "folder" ? result.folder : undefined,
        });
      } else if (result.kind === "notKnown" || result.kind === "download") {
        show({ problem: result.kind });
      } else if (foldersOf && "isRestartNeeded" in result) {
        const others = answered.filter((id) => id !== foldersOf);
        answered = result.isRestartNeeded ? [...others, foldersOf] : others;
      }
      // A refresh can time out independently of the write. A known success
      // still closes the dialog. A missing reply never repeats the change.
      await refreshList();
      show({ isSaving: false });
      return !isClosed && result.kind === "done" ? result : undefined;
    }

    setPage(live);
    const stop = watch(source.environments.list, () => {
      // A timeout from a refresh already in flight cannot supersede this reading.
      reading++;
      updateList();
    });
    live.refresh();
    const unfocus =
      surface &&
      addWindowSignalListener(({ kind }) => {
        if (kind === "focus" && !live.isSaving) {
          void refreshList();
        }
      }, surface);
    return () => {
      isClosed = true;
      scan?.abort();
      unfocus?.();
      stop();
    };
  }, [writer, source, surface]);

  return page;
});
