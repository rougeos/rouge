// The controller of the dialog of a disk that cannot be ejected (kit/docs/app-structure.md): one flow
// for the process (diskFlow.ts), over the disk service's file, the compositor's feed and the look at who
// holds a disk.
import { useSyncExternalStore } from "react";
import { startApp } from "@rouge-kit/apps";
import type { Text } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import type { InputBegan } from "@rouge-kit/react/platform";
import { quitApps, watchApps, watchLocked, watchQuit, type ToldApps } from "@rouge-kit/shell-feed";
import { accounts, apps, foreignName, useSystemValue } from "@rouge-kit/system";
import { diskHoldersOf } from "@rouge-kit/system/disk-holders";
import { diskName, disks, disksAt, DiskText } from "@rouge-kit/system/disks";
import { diskFlow, type DiskFlow } from "./diskFlow.ts";
import { diskUsers, type DiskApp, type DiskUsers } from "./diskHolders.ts";
import { named } from "./plainText.ts";

//
// Types.
//

export interface DiskQuestionController {
  /** The dialog; undefined while there is none. */
  /** `openCount`: how many of the apps have a window, and so can be asked to quit. */
  readonly question: { readonly disk: Text; readonly users: DiskUsers; readonly openCount: number; readonly isStillOpen: boolean; readonly hasLetGo: boolean } | undefined;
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
    quitWindows: (ids) => quitApps("disk", ids),
    watchQuit: (listener) => void watchQuit(({ by, word, appId }) => by === "disk" && listener(word, appId)),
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
  const list = useSystemValue(accounts.list);

  const appOf = (id: string) =>
    installed.kind === "value" ? { name: installed.value.names.get(id), icon: installed.value.icons.get(id) } : {};
  // An account that this person may not read is named as it signs in.
  const personOf = (signInName: string) =>
    (list.kind === "value" ? list.value.others.find((other) => other.signInName === signInName)?.displayName : undefined) ?? signInName;

  const stage = view?.stage;
  // The disk's name is whoever named it's: as every foreign name in a question is drawn.
  const written = view?.item.disk.name;
  const said = written && foreignName(written.text);
  const disk = view && diskName({ ...view.item.disk, name: written && said !== undefined ? new DiskText(said, written.isExact) : undefined });

  return {
    question: view && stage && stage.kind !== "waiting"
      ? { disk: disk!, users: diskUsers(stage.holders, view.item.heldBy.map(personOf), appOf), openCount: stage.openIds.length, isStillOpen: stage.kind === "stillOpen", hasLetGo: stage.hasLetGo }
      : undefined,
    waiting: stage?.kind === "waiting" ? { disk: disk!, apps: stage.appIds.map((id) => { const { name } = appOf(id); return name === undefined ? id : named(name); }) } : undefined,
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
