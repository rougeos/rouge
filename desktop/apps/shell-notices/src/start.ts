// The notices of the running desktop: their tables given to the desktop's database, the five sources
// of its own watched and the apps' fetched, once for the process, from the first part that asks. The
// rules are rules.ts's and the files the database's (@rouge-kit/shell-db); here the rules are given
// what they need.
//
// Each source is watched from the start and none polls: a helper that wakes for a change, and the
// compositor's feed. What is said to a session is read once, then no longer watched, so that its
// helper ends.
import { log } from "@rouge-kit/react/platform";
import { giveTables } from "@rouge-kit/shell-db";
import { sayOfOffer, watchAppsOffered, watchDesktopArea, watchGameMode, watchLocked } from "@rouge-kit/shell-feed";
import { watchAppStates } from "@rouge-kit/shell-app-states/watch";
import { apps, current, fileDialogFailure, notices as said, power, storage, takeAppNotices, watch, type AppEnd, type Source } from "@rouge-kit/system";
import { disks, disksAt } from "@rouge-kit/system/disks";
import { followApps } from "./appNotices.ts";
import { createNotices, NOTICE_TABLES, type Notices } from "./rules.ts";

//
// The notices, one for the process.
//

/** A check's own disk service. */
const { ROUGE_DISKS_FILE: file, ROUGE_DISKS_SOCKET: socket } = process.env;
const diskService = file && socket ? disksAt({ file, socket, isMountRoot: async () => true }) : disks;

let started: Promise<Notices> | undefined;

/** Calls `use` with each value of `source`, and with the one it has. */
function follow<T>(source: Source<T>, use: (value: T) => void): () => void {
  const read = () => {
    const now = current(source);
    if (now.kind === "value") {
      use(now.value);
    }
  };
  const stop = watch(source, read);
  read();
  return stop;
}

/** As `setTimeout`; gives what calls it off. */
function later(run: () => void, ms: number): () => void {
  const timer = setTimeout(run, ms);
  return () => clearTimeout(timer);
}

async function start(): Promise<Notices> {
  // Before the first wait: a part that asks for the notices may query them in the same render.
  const store = await giveTables(NOTICE_TABLES);
  const notices = createNotices(store, Date.now, sayOfOffer);

  // A game with game mode before all: once neither that nor the lock is there, what waited comes.
  if (watchGameMode(game => notices.setGameMode(game?.isOn === true)).now?.isOn) {
    notices.setGameMode(true);
  }
  // Then the lock: until the compositor has said, nothing is shown or counted as seen.
  notices.setLocked(watchLocked(notices.setLocked).now !== false);
  watchDesktopArea(area => notices.setColumnOpen((area?.end ?? 0) > 0));

  // The ends come from where windows are known too: one that the dialog of a failed start has is not
  // said here as well.
  let quits: readonly AppEnd[] = [];
  const ends = () => {
    const names = current(apps.names);
    // An app is one that is installed: any program can have a unit of any name.
    notices.runs(quits, names.kind === "value" ? id => names.value.apps.has(id) : undefined);
  };
  quits = watchAppStates(states => {
    quits = states.quits;
    ends();
  }).now.quits;
  watch(apps.names, ends);
  ends();

  const dialog = () => {
    const failed = current(fileDialogFailure);
    const names = current(apps.names);
    if (failed.kind === "value") {
      // An app that is in a list that is not whole yet is installed all the same.
      const isKnown = names.kind === "value" && (names.value.isWhole || names.value.apps.has(failed.value.app));
      notices.fileDialog(failed.value, isKnown ? id => names.value.apps.has(id) : undefined);
    }
  };
  watch(fileDialogFailure, dialog);
  watch(apps.names, dialog);
  dialog();

  // The offer of the apps the person had open: told once it is known which of them are still here.
  let offered: readonly string[] = [];
  const tellOffer = () => {
    const names = current(apps.names);
    if (offered.length === 0 || (names.kind === "value" && names.value.isWhole)) {
      notices.offer(offered, id => names.kind === "value" && names.value.apps.has(id));
    }
  };
  offered = watchAppsOffered(list => {
    offered = list;
    tellOffer();
  }).now;
  watch(apps.names, tellOffer);
  tellOffer();

  followApps({
    notices,
    installed: () => {
      const names = current(apps.names);
      return names.kind === "value" && names.value.isWhole ? names.value.apps : undefined;
    },
    watchInstalled: read => void watch(apps.names, read),
    take: takeAppNotices,
    later,
    log,
  });
  follow(storage.report, notices.storage);
  follow(power.battery, notices.battery);
  follow(diskService.state, notices.disks);
  // Read once. `watch` may call before it has returned, so the helper is let go from both places.
  let isSaid = false;
  let stop: (() => void) | undefined;
  const read = () => {
    const now = current(said.session);
    if (!isSaid && now.kind !== "unknown") {
      isSaid = true;
      if (now.kind === "value") {
        notices.session(now.value);
      }
    }
    if (isSaid) {
      stop?.();
      stop = undefined;
    }
  };
  stop = watch(said.session, read);
  read();

  return notices;
}

export function startNotices(): Promise<Notices> {
  started ??= start();
  return started;
}

/** Says that a join the person asked for failed. */
export function tellJoinFailed(network: string): void {
  void startNotices().then(notices => notices.joinFailed(network));
}
