// The controller of the dialog of a disk that cannot be ejected (kit/docs/app-structure.md): one flow
// for the process (diskFlow.ts), over the disk service's file, the compositor's feed and the look at who
// holds a disk.
import { useSyncExternalStore } from "react";
import { startApp } from "@rouge-kit/apps";
import type { Text } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { quitApps, watchApps, watchLocked, type ToldApps } from "@rouge-kit/shell-feed";
import { accounts, apps, forceQuit, useSystemValue, type AppRuns } from "@rouge-kit/system";
import { diskHoldersOf } from "@rouge-kit/system/disk-holders";
import { diskName, disks, disksAt } from "@rouge-kit/system/disks";
import { diskFlow, type DiskFlow } from "./diskFlow.ts";
import { diskUsers, type DiskApp, type DiskUsers } from "./diskHolders.ts";

//
// Types.
//

export interface DiskQuestionController {
  /** The dialog; undefined while there is none. */
  readonly question: { readonly disk: Text; readonly users: DiskUsers; readonly isStillOpen: boolean } | undefined;
  /** The notice while apps quit, with the names of those waited for. */
  readonly waiting: { readonly disk: Text; readonly apps: readonly string[] } | undefined;
  readonly drawing: number | undefined;
  readonly drawn: (drawing: number) => void;
  /** Brings the app forward. The dialog goes, as it would cover the app. */
  readonly show: (app: DiskApp) => void;
  readonly quitAndEject: (input: InputBegan | undefined) => void;
  readonly tryAgain: (input: InputBegan | undefined) => void;
  readonly cancel: () => void;
}

//
// The flow, one for the process.
//

/** A check's own disk service and look. */
const { ROUGE_DISKS_FILE: file, ROUGE_DISKS_SOCKET: socket, ROUGE_DISK_HOLDERS: helper } = process.env;

const service = file && socket ? disksAt({ file, socket, isMountRoot: async () => true }) : disks;

let flow: DiskFlow | undefined;
let runs: AppRuns | undefined;

function theFlow(): DiskFlow {
  return (flow ??= diskFlow({
    watchDisks: (listener) => void service.state.observe(listener, () => listener(undefined), () => listener(undefined)),
    watchWindows: (listener) => {
      const tell = (told: ToldApps | undefined) => listener(told && new Map(told.apps.map(({ id, windows }) => [id, windows])));
      tell(watchApps(tell).now);
    },
    watchLocked: (listener) => void watchLocked(listener),
    look: (attachment) => diskHoldersOf(attachment, file, helper),
    eject: (attachment) => service.eject(attachment),
    quitWindows: quitApps,
    // As the menu bar's Quit does for an app with no window: every start of it there is.
    stop: (id) => {
      for (const run of runs?.runs.filter((run) => run.id === id) ?? []) {
        void forceQuit(run.start);
      }
    },
    after: (ms, then) => {
      const timer = setTimeout(then, ms);
      return () => clearTimeout(timer);
    },
    now: Date.now,
    log,
  }));
}

//
// Controller.
//

export const useDiskQuestion = controller(function useDiskQuestion(): DiskQuestionController {
  const { view: now, subscribe, drawn, quitAndEject, tryAgain, cancel } = theFlow();
  const view = useSyncExternalStore(subscribe, now);
  const installed = useSystemValue(apps.names);
  const started = useSystemValue(apps.runs);
  const list = useSystemValue(accounts.list);
  runs = started.kind === "value" ? started.value : undefined;

  const appOf = (id: string) =>
    installed.kind === "value" ? { name: installed.value.names.get(id), icon: installed.value.icons.get(id) } : {};
  // An account that this person may not read is named as it signs in.
  const personOf = (signInName: string) =>
    (list.kind === "value" ? list.value.others.find((other) => other.signInName === signInName)?.displayName : undefined) ?? signInName;

  const stage = view?.stage;
  const disk = view && diskName(view.item.disk);

  return {
    question: view && stage && stage.kind !== "waiting"
      ? { disk: disk!, users: diskUsers(stage.holders, view.item.heldBy.map(personOf), appOf), isStillOpen: stage.kind === "stillOpen" }
      : undefined,
    waiting: stage?.kind === "waiting" ? { disk: disk!, apps: stage.appIds.map((id) => appOf(id).name ?? id) } : undefined,
    drawing: view?.drawing,
    drawn,
    show: (app) => {
      startApp(app.id, { isAlreadyRunning: true }).catch((error: Error) => log(`[disk] an app could not be brought forward: ${error.message}`));
      cancel();
    },
    quitAndEject,
    tryAgain,
    cancel,
  };
});
