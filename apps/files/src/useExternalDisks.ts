import { useContext, useLayoutEffect, useRef, useState, type ContextType } from "react";
import { addWindowSignalListener, controller, SurfaceContext } from "@rouge-kit/react";
import { current, watch } from "@rouge-kit/system";
import { canBeTakenOut, diskName, volumeName, type Disk, type Disks, type DisksState, type OpenedVolume, type Volume } from "@rouge-kit/system/disks";
import { VolumeFolders } from "./folderCache.ts";
import type { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";

export interface ExternalVolume {
  readonly id: string;
  readonly name: string;
  readonly isReadOnly: boolean;
  readonly isDisabled?: boolean;
  readonly isOpening?: boolean;
  readonly unavailable?: "locked" | "unreadable";
}

export interface ExternalDisk {
  readonly id: string;
  readonly name: string;
  readonly number?: number;
  readonly status: "unused" | "ready" | "ejecting" | "unknown";
  readonly volumes: readonly ExternalVolume[];
}

// Only a live New Window command carries this. The saved window row
// always describes a location in the Files folder.
export interface VolumeLocation {
  readonly volume: string;
  readonly path: string;
  readonly opening: number;
  readonly again: OpenedVolume["again"];
}

export interface ExternalDisksController {
  readonly disks: readonly ExternalDisk[];
  readonly opening?: string;
  readonly active:
    | { readonly volume: string; readonly folders: VolumeFolders; readonly initial: VolumeLocation }
    | { readonly volume: string; readonly folders: NonNullable<ContextType<typeof FolderCacheContext>>; readonly initial?: undefined }
    | undefined;
  readonly problem?: { readonly id: string; readonly kind: "open" | "eject" | "busy" | "unknown" | "write" };
  readonly open: (volume: string) => void;
  readonly leave: () => void;
  readonly eject: (attachment: string) => void;
  readonly dismissProblem: () => void;
  /** Asks again for what the problem is about. */
  readonly retryProblem: () => void;
}

interface Visit {
  readonly attachment: string;
  readonly volume: string;
  readonly previousEject: number;
  opening: number | undefined;
}

interface Request {
  readonly attachment: string;
  readonly volume?: string;
  readonly stop: AbortController;
}

// Share the start of a request with other windows before the watch can
// report it. Each window still owns its own reader and safety checks.
interface Windows {
  readonly refresh: Set<() => void>;
  readonly requests: Set<Request>;
  readonly numbers: Map<string, number>;
  readonly withheld: Map<string, number>;
}

const windows = new WeakMap<Disks, Windows>();

function diskNumbers(disks: readonly Disk[], numbers: Map<string, number>) {
  const names = disks.map(disk => String(diskName({ ...disk, number: 1 })));
  numbers.forEach((_, id) => {
    if (!disks.some(disk => disk.attachment === id)) {
      numbers.delete(id);
    }
  });
  // The service numbers equal names. The sidebar omits the name on a
  // numbered disk, so two pairs of matching drives need four numbers.
  const used = new Set(numbers.values());
  disks.forEach((disk, index) => {
    const matches = names.indexOf(names[index]) !== names.lastIndexOf(names[index]);
    if (!numbers.has(disk.attachment) && (matches || disk.number > 1)) {
      let number = disk.number;
      while (used.has(number)) {
        number++;
      }
      numbers.set(disk.attachment, number);
      used.add(number);
    }
  });
  return names;
}

function canOpen(volume: Volume) {
  return volume.state === "closed" || volume.state === "open" || volume.state === "failed";
}

// A drive that was ejected and stays connected, as a card in its reader does,
// is gone for the person until a volume of it is opened again. The record of
// its eject lasts until they sign out or the disk service starts again, and
// only the 20 newest are kept. A volume at rest was opened since.
function isEjected(state: DisksState, disk: Disk) {
  return canBeTakenOut(state, disk.attachment) !== undefined && !disk.volumes.some(volume => volume.rest);
}

function lastEject(state: DisksState, attachment: string) {
  return state.ejected.find(disk => disk.attachment === attachment)?.eject ?? 0;
}

export const useExternalDisks = controller(function useExternalDisks(
  isVisible: boolean, source?: Disks, initialVolume?: VolumeLocation,
): ExternalDisksController | undefined {
  const surface = useContext(SurfaceContext);
  const closed = useContext(FilesWindowContext)?.closed;
  const [page, setPage] = useState<ExternalDisksController>();
  const initial = useRef(initialVolume);
  const visibility = useRef<((isVisible: boolean) => void) | undefined>(undefined);

  useLayoutEffect(() => {
    if (!source || closed?.aborted) {
      setPage(undefined);
      return;
    }
    const service = source;
    const shared: Windows = windows.get(service) ?? {
      refresh: new Set(), requests: new Set(), numbers: new Map(), withheld: new Map(),
    };
    windows.set(service, shared);
    const refreshAll = () => shared.refresh.forEach(refresh => refresh());
    const checks = new Map<string, { since: number; isSafe: boolean }>();
    const ejecting = new Set<Request>();
    let isShown = false;
    let hasFocus = !surface;
    let isClosed = false;
    let shown: ExternalDisksController | undefined;
    let problem: ExternalDisksController["problem"];
    let latest: Request | undefined;
    let pending: (Visit & Request) | undefined;
    let active: (Visit & { folders: VolumeFolders; closing: AbortSignal; initial: VolumeLocation }) | undefined;

    function leave() {
      pending?.stop.abort();
      pending = undefined;
      if (active) {
        active.closing.removeEventListener("abort", refresh);
        void active.folders.close().catch(() => {});
        active = undefined;
      }
    }

    // A new busy result can follow a missed closing, even if the opening
    // number stayed the same. Release the old visit in that case too.
    function matches(state: DisksState, visit: Visit) {
      const disk = state.disks.find(item => item.attachment === visit.attachment);
      const volume = disk?.volumes.find(item => item.volume === visit.volume);
      if (!disk || !volume || disk.closing || disk.isUsedByAnother ||
        lastEject(state, disk.attachment) > visit.previousEject) {
        return false;
      }
      if (volume.state === "open") {
        visit.opening ??= volume.opening;
        return visit.opening !== undefined && volume.opening === visit.opening;
      }
      return visit.opening === undefined && (canOpen(volume) || volume.state === "opening");
    }

    function status(disk: Disk): ExternalDisk["status"] {
      const { attachment, takingOut: { now, since } } = disk;
      const requests = Array.from(shared.requests).filter(r => r.attachment === attachment);
      const isEjecting = !!disk.closing || requests.some(r => !r.volume);
      const isInUse = requests.length > 0 || disk.alsoOpenFor.length > 0 || disk.isUsedByAnother ||
        disk.volumes.some(item => item.state === "opening" || item.state === "open" || item.state === "closing");
      if (isEjecting || isInUse || !isShown || !hasFocus || now !== "safe" || since === undefined ||
        shared.withheld.get(attachment) === since) {
        checks.delete(attachment);
        return isEjecting ? "ejecting" : isInUse || now === "notSafe" ? "ready" : "unknown";
      }

      // An answer belongs to this showing only, even when the same
      // attachment and number return before a delayed watch catches up.
      const previous = checks.get(attachment);
      if (previous?.since === since) {
        return previous.isSafe ? "unused" : "unknown";
      }
      const check = { since, isSafe: false };
      checks.set(attachment, check);
      void service.isSafeNow(attachment, since).catch(() => false).then(isSafe => {
        if (checks.get(attachment) !== check) {
          return;
        }
        if (isSafe) {
          check.isSafe = true;
          refresh();
        } else {
          // A newer read can disprove an earlier yes in a second window
          // while the shared watch still shows the old number.
          shared.withheld.set(attachment, since);
          refreshAll();
        }
      });
      return "unknown";
    }

    function refresh() {
      if (isClosed) {
        return;
      }
      const reading = current(service.state);
      if (reading.kind !== "value") {
        leave();
        checks.clear();
        latest = undefined;
        problem = undefined;
        shown = undefined;
        setPage(undefined);
        return;
      }
      const state = reading.value;
      // A queued eject may be refused without ever reaching closing.
      // Stop a pending open, but keep a live reader until Kit retires it.
      if (active && (active.closing.aborted || !matches(state, active)) ||
        pending && (!matches(state, pending) ||
          Array.from(shared.requests).some(r => r.attachment === pending?.attachment && !r.volume))) {
        leave();
      }
      for (const id of new Set([...shared.withheld.keys(), ...checks.keys()])) {
        if (!state.disks.some(disk => disk.attachment === id)) {
          shared.withheld.delete(id);
          checks.delete(id);
        }
      }
      const connected = state.disks.filter(disk => !isEjected(state, disk));
      const names = diskNumbers(connected, shared.numbers);
      const disks = connected.map((disk, index): ExternalDisk => {
        const id = disk.attachment;
        const name = names[index];
        const volumes = disk.volumes.map(item => String(volumeName({ ...item, number: 1 })));
        return {
          id, name, number: shared.numbers.get(id), status: status(disk),
          volumes: disk.volumes.map((item, i) => ({
            id: item.volume,
            name: volumes.indexOf(volumes[i]) === volumes.lastIndexOf(volumes[i]) ? volumes[i] : String(volumeName(item)),
            isReadOnly: item.readOnly !== undefined,
            isOpening: pending?.volume === item.volume || item.state === "opening",
            isDisabled: !canOpen(item) || disk.isUsedByAnother || pending?.volume === item.volume,
            unavailable: item.state === "encrypted" ? "locked" : item.state === "notReadable" ? "unreadable" : undefined,
          })),
        };
      });
      if (latest && !disks.some(disk => disk.id === latest?.attachment && (latest?.volume
        ? disk.volumes.some(v => v.id === latest?.volume) : disk.status !== "unused"))) {
        latest = undefined;
        problem = undefined;
      }
      const next: ExternalDisksController = {
        disks, opening: pending?.volume, problem,
        active: active && { volume: active.volume, folders: active.folders, initial: active.initial },
        open: volume => {
          if (shown !== next) {
            return;
          }
          const disk = disks.find(drive => drive.volumes.some(item => item.id === volume && !item.isDisabled));
          if (disk && disk.status !== "ejecting") {
            void open(state, disk.id, volume);
          }
        },
        leave: () => {
          if (shown === next) {
            leave();
            latest = undefined;
            problem = undefined;
            refresh();
          }
        },
        eject: id => {
          const disk = disks.find(item => item.id === id);
          if (shown === next && disk && disk.status !== "ejecting") {
            void eject(state, id);
          }
        },
        dismissProblem: () => {
          if (shown === next) {
            latest = undefined;
            problem = undefined;
            refresh();
          }
        },
        retryProblem: () => {
          if (next.problem?.kind === "open") {
            next.open(next.problem.id);
          } else if (next.problem) {
            next.eject(next.problem.id);
          }
        },
      };
      shown = next;
      setPage(next);
    }

    function begin(state: DisksState, request: Request) {
      // Never reuse the advice from before this request, even after a
      // lost reply. A later safe interval needs its own confirmation.
      const disk = state.disks.find(item => item.attachment === request.attachment);
      if (disk?.takingOut.now === "safe" && disk.takingOut.since !== undefined) {
        shared.withheld.set(request.attachment, disk.takingOut.since);
      }
      latest = request;
      problem = undefined;
      shared.requests.add(request);
      refreshAll();
    }

    async function open(state: DisksState, attachment: string, volume: string, from?: VolumeLocation) {
      leave();
      const request = {
        attachment, volume, stop: new AbortController(), previousEject: lastEject(state, attachment),
        opening: state.disks.find(d => d.attachment === attachment)?.volumes.find(v => v.volume === volume)?.opening,
      };
      pending = request;
      begin(state, request);
      try {
        // A second window must never mount the disk again. Kit checks
        // the original opening and eject number before and after the read.
        const answer = from ? await from.again() : await service.open(volume, { signal: request.stop.signal });
        if (answer.kind !== "opened") {
          if (pending === request && latest === request) {
            problem = { id: volume, kind: "open" };
          }
          return;
        }
        const closing = answer.untilClosing();
        const reading = current(service.state);
        if (pending !== request || closing.aborted || reading.kind !== "value" ||
          request.opening !== undefined && request.opening !== answer.opening ||
          !matches(reading.value, { ...request, opening: answer.opening })) {
          await answer.folder.close();
          return;
        }
        const location = { volume, opening: answer.opening, again: answer.again, path: from?.path ?? "" };
        active = { ...request, opening: answer.opening, folders: new VolumeFolders(answer), closing, initial: location };
        closing.addEventListener("abort", refresh, { once: true });
      } catch {
        if (pending === request && latest === request) {
          problem = { id: volume, kind: "open" };
        }
      } finally {
        if (pending === request) {
          pending = undefined;
        }
        shared.requests.delete(request);
        refreshAll();
      }
    }

    async function eject(state: DisksState, attachment: string) {
      const request = { attachment, stop: new AbortController() };
      ejecting.add(request);
      begin(state, request);
      try {
        const result = await service.eject(attachment, { signal: request.stop.signal });
        // A numbered busy reply belongs to the desktop's disk-in-use dialog.
        if (latest === request && result.kind !== "busy" && result.kind !== "done" && result.kind !== "gone") {
          const kind = result.kind === "unavailable" && result.reason === "busy" ? "busy"
            : result.kind === "notKnown" ? "unknown" : result.kind === "failed" ? "write" : "eject";
          problem = { id: attachment, kind };
        }
      } catch {
        if (latest === request) {
          problem = { id: attachment, kind: "unknown" };
        }
      } finally {
        ejecting.delete(request);
        shared.requests.delete(request);
        refreshAll();
      }
    }

    const stop = watch(service.state, refresh);
    shared.refresh.add(refresh);
    const from = initial.current;
    initial.current = undefined;
    if (from) {
      const reading = current(service.state);
      if (reading.kind === "value") {
        const disk = reading.value.disks.find(d => !d.closing && !d.isUsedByAnother && d.volumes.some(
          v => v.volume === from.volume && v.state === "open" && v.opening === from.opening,
        ));
        if (disk && !Array.from(shared.requests).some(r => r.attachment === disk.attachment && !r.volume)) {
          void open(reading.value, disk.attachment, from.volume, from);
        }
      }
    }
    const unlisten = surface && addWindowSignalListener(({ kind }) => {
      if (kind !== "shown") {
        hasFocus = kind === "focus";
      }
      checks.clear();
      refresh();
    }, surface);
    visibility.current = value => {
      isShown = value;
      refresh();
    };
    const close = () => {
      isClosed = true;
      latest = undefined;
      shown = undefined;
      leave();
      ejecting.forEach(request => request.stop.abort());
      checks.clear();
      shared.refresh.delete(refresh);
      stop();
      unlisten?.();
      visibility.current = undefined;
      setPage(undefined);
    };
    closed?.addEventListener("abort", close, { once: true });
    return () => {
      closed?.removeEventListener("abort", close);
      if (!isClosed) {
        close();
      }
    };
  }, [source, closed, surface]);

  useLayoutEffect(() => { visibility.current?.(isVisible); }, [source, closed, surface, isVisible]);
  return source && !closed?.aborted ? page : undefined;
});
