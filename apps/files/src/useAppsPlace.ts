// What the Apps place shows and does (T771): the installed apps by name and icon, then those removed
// with their data kept, and starting one. It reads the session's list of apps (names in the person's
// language, icons) and the apps service (what was removed, whether there is data). Nothing here
// changes an app or its data: removing, resetting and reinstalling are only in the canvas's sample.
import { useContext, useEffect, useLayoutEffect, useRef, useState } from "react";
import { startApp, type StartResult } from "@rouge-kit/apps";
import type { Text } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import {
  apps, appsService, callService, followAppChanges, useSystemValue, type AppIconFile, type AppNames, type InstalledApps, type KeptApp,
} from "@rouge-kit/system";
import { FilesWindowContext } from "./useWindowState.ts";

//
// Types.
//

export interface AppEntry {
  /** Also the name of the app's folder in Apps. */
  readonly id: string;
  /** Changes on every replacement of this record, also with the same id. */
  readonly revision: number;
  readonly name: string;
  /** Said only by the questions of the canvas's sample: the list does not show it. */
  readonly publisher?: string;
  readonly isInstalled: boolean;
  readonly isSystemApp: boolean;
  /** Undefined where nothing says whether there is data to keep. */
  readonly hasData?: boolean;
  readonly size?: string;
  readonly icon: AppIconFile | undefined;
}

export type AppQuestion = "remove" | "reinstall" | "showData" | "uninstalled" | "startFailed" | "noAnswer";

export interface AppsPlaceController {
  readonly entries: readonly AppEntry[];
  /** Whether the installed apps are read. While it is not `ready`, no entry says nothing. */
  readonly status: "loading" | "ready" | "unavailable";
  /** Not every place apps are installed in was read: some may be missing. */
  readonly isIncomplete: boolean;
  /** Whether the removed apps are read. While they are not, none of them may be among the entries. */
  readonly removed: "reading" | "known" | "unknown";
  /** Removed apps that the service did not list. */
  readonly leftOut: number;
  readonly isRemovalOffered: boolean;
  readonly isReinstallOffered: boolean;
  readonly isGroupedByStatus: boolean;
  /** The question over the window, about one record: it closes when that record goes. */
  readonly prompt: { readonly app: AppEntry; readonly question: AppQuestion } | undefined;
  readonly message: Text | undefined;
  readonly deletionFailure: AppEntry | undefined;
  readonly groupByStatus: (isGroupedByStatus: boolean) => void;
  readonly ask: (app: AppEntry, question: AppQuestion) => void;
  readonly cancel: () => void;
  readonly act: (app: AppEntry, action: "open" | "reinstall" | "keep" | "reset" | "delete") => void;
}

interface Records {
  readonly revision: number;
  readonly isInstalled: boolean;
  readonly installation: string | undefined;
}

//
// Constants.
//

// A revision is never used again, also for an app that went and came back.
let revisions = 0;

// The picture the service kept of a removed app, which it names by its whole path.
function keptIcon(app: KeptApp): AppIconFile | undefined {
  if (app.icon.kind !== "value") return undefined;
  const at = /^(\/.*)\/(icon\.(?:svg|png))$/.exec(app.icon.value);
  return at ? { folder: at[1], file: at[2], stamp: String(app.removedAt) } : undefined;
}

// The session's list says which apps are installed, ours among them; the service says which of them
// have data, and which removed ones kept theirs. The service does not list the desktop's own parts.
function listed(names: AppNames, service: InstalledApps | undefined) {
  const known = new Map(service?.apps.map(app => [app.id, app]));
  const installed = Array.from(names.apps).filter(([, app]) => !app.isUnlisted).map(([id, app]) => {
    const record = known.get(id)?.installation;
    return {
      id, name: names.names.get(id) || id, icon: names.icons.get(id), isInstalled: true, isSystemApp: app.isSystem,
      hasData: known.get(id)?.hasData, installation: record?.kind === "value" ? record.value : undefined,
    };
  });
  const kept = service?.kept.kind === "value" ? service.kept.value : [];
  const removed = kept.filter(app => !names.apps.has(app.id) && app.hasData !== false).map(app => ({
    id: app.id, name: app.name.kind === "value" ? app.name.value : app.id, icon: keptIcon(app),
    isInstalled: false, isSystemApp: false, hasData: app.hasData,
    installation: app.branches.map(branch => branch.installation).sort().join(" ") || undefined,
  }));
  return [...installed, ...removed];
}

//
// Controller.
//

export const useAppsPlace = controller(function useAppsPlace(isShown: boolean): AppsPlaceController | undefined {
  const closed = useContext(FilesWindowContext)?.closed;
  const source = useSystemValue(isShown ? apps.names : undefined);
  const names = source.kind === "value" ? source.value : undefined;

  // The service's list, read when the place is shown and again at every change it or the session
  // tells of. A change during a read asks for one more, so that no answer is older than a change.
  const [reading, setReading] = useState<{ readonly list?: InstalledApps; readonly isFailed: boolean }>({ isFailed: false });
  const readAgain = useRef<() => void>(undefined);
  useEffect(() => {
    if (!isShown) return;
    const over = new AbortController();
    let isReading = false;
    let isOld = false;
    const read = async () => {
      isOld = true;
      if (isReading) return;
      isReading = true;
      while (isOld && !over.signal.aborted) {
        isOld = false;
        const result = await callService(appsService.list, {}, { signal: over.signal }).catch(() => undefined);
        if (over.signal.aborted) break;
        // After a failure the removed apps stay as last read, and nothing is said of any data.
        setReading(last => result?.kind === "done" ? { list: result.value, isFailed: false } : { list: last.list, isFailed: true });
      }
      isReading = false;
    };
    const changes = followAppChanges(() => void read());
    readAgain.current = () => void read();
    void read();
    return () => {
      readAgain.current = undefined;
      changes.stop();
      over.abort();
    };
  }, [isShown]);
  const lastNames = useRef(names);
  useEffect(() => {
    // Also the list that comes after a while without one.
    if (!names) return;
    if (lastNames.current && lastNames.current !== names) readAgain.current?.();
    lastNames.current = names;
  }, [names]);

  const { list, isFailed } = reading;
  const records = useRef(new Map<string, Records>());
  const found = names ? listed(names, list) : [];
  const entries: readonly AppEntry[] = found.map(({ installation, ...app }) => {
    const last = records.current.get(app.id);
    const isSame = last && last.isInstalled === app.isInstalled
      && (!installation || !last.installation || installation === last.installation);
    const revision = isSame ? last.revision : ++revisions;
    records.current.set(app.id, { revision, isInstalled: app.isInstalled, installation: installation ?? (isSame ? last.installation : undefined) });
    return { ...app, revision, hasData: isFailed ? undefined : app.hasData };
  });
  if (names?.isWhole) {
    const here = new Set(found.map(app => app.id));
    for (const id of records.current.keys()) {
      if (!here.has(id)) records.current.delete(id);
    }
  }

  const [isGroupedByStatus, groupByStatus] = useState(true);
  const [asked, setAsked] = useState<{ readonly app: AppEntry; readonly question: AppQuestion }>();
  // A failure is said of the app as it was started, also when it has gone by then.
  const isFailure = asked?.question === "startFailed" || asked?.question === "noAnswer";
  const record = !asked || isFailure ? asked?.app
    : entries.find(app => app.id === asked.app.id && app.revision === asked.app.revision);
  const prompt = isShown && asked && record ? { app: record, question: asked.question } : undefined;
  useLayoutEffect(() => {
    if (asked && !prompt) setAsked(undefined);
  }, [asked, prompt]);

  // An answer counts for the visit and the window that pressed, and only for the latest press.
  const visit = useRef(0);
  useLayoutEffect(() => () => {
    visit.current += 1;
  }, [isShown, closed]);
  const starting = useRef(new Set<string>());
  const start = (app: AppEntry) => {
    const { id } = app;
    if (starting.current.has(id)) return;
    starting.current.add(id);
    const pressed = ++visit.current;
    const answered = (result: StartResult | undefined) => {
      starting.current.delete(id);
      if (visit.current !== pressed || closed?.aborted) return;
      const kind = result?.kind;
      if (kind === "activated" || kind === "started" || kind === "canceled") return;
      setAsked(open => open ?? { app, question: kind === "noAnswer" ? "noAnswer" : "startFailed" });
    };
    // Called in the press's own turn, so that the app comes to the front for it.
    void startApp(id).then(answered, () => answered(undefined));
  };

  if (!isShown) return undefined;
  return {
    entries,
    status: source.kind === "noService" ? "unavailable" : !names || !names.isWhole && !entries.length ? "loading" : "ready",
    isIncomplete: !!names && !names.isWhole && entries.length > 0,
    removed: isFailed || !!list && (list.kept.kind !== "value" || list.keptApps !== "known") ? "unknown"
      : list ? "known" : "reading",
    leftOut: list?.keptLeftOut.kind === "value" ? list.keptLeftOut.value : 0,
    isRemovalOffered: false,
    isReinstallOffered: false,
    isGroupedByStatus,
    prompt,
    message: undefined,
    deletionFailure: undefined,
    groupByStatus,
    ask: (app, question) => setAsked({ app, question }),
    cancel: () => setAsked(undefined),
    act: (app, action) => {
      if (action === "open" && app.isInstalled) start(app);
    },
  };
});
