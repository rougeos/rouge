// The state the folder access round shares between the first-start dialog, the app's window and its
// page in Settings (T2891): one answer, in memory. What is under it sees the sample computer with the
// round's two apps, and reads and changes that answer through useFolderAccess and useSystem.
import { useContext, useState, type FC, type ReactNode } from "react";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { isEveryFolder, type AskedFolder } from "@rouge-kit/system";
import { CHOOSABLE, FOLDER_CASES, flowApps, NEW_APP, SAMPLE_ASKS, type FolderCaseId, type FolderOffers } from "./folderSamples.ts";
import { withFolder, type FolderHeld } from "./folderHeld.ts";
import { useFolderAccess } from "./useFolderAccess.ts";
import { COMPUTER, useSystem } from "./useSystem.ts";
import { FolderFlowContext, type FolderFlow } from "./folder-flow-context.ts";

//
// Constants.
//

const FAKES: readonly Fake[] = [
  fake(useSystem, function useFlowSystem() {
    const { hasNotifications } = useContext(FolderFlowContext);
    return { ...COMPUTER, apps: flowApps(hasNotifications) };
  }),
  fake(useFolderAccess, function useFlowAccess(appId: string) {
    const { accessOf } = useContext(FolderFlowContext);
    return accessOf(appId);
  }),
];

const NOTHING: FolderHeld = { isAll: false, folders: [] };

/** What an app holds that was allowed what it asks for. */
const allowedAll = (asks: readonly AskedFolder[] | undefined): FolderHeld =>
  asks === undefined ? NOTHING : isEveryFolder(asks) ? { isAll: true, folders: [] } : { isAll: false, folders: asks };

//
// Props.
//

interface FolderFlowProviderProps {
  readonly folderCase: FolderCaseId;
  /** The app was opened before and allowed all folders, as it was asked for then. */
  readonly hasOlderYes: boolean;
  /** What Add offers in Settings: any folder that may be given, or only what the app asked for. */
  readonly offers: FolderOffers;
  readonly children: ReactNode;
}

//
// Component.
//

export const FolderFlowProvider: FC<FolderFlowProviderProps> = props => {
  const { folderCase, hasOlderYes, offers, children } = props;
  const { asks, publisher = "example.org" } = FOLDER_CASES[folderCase];
  const first: FolderHeld = hasOlderYes ? { ...allowedAll(asks), isAll: true } : allowedAll(asks);
  const [isOpened, setIsOpened] = useState(hasOlderYes);
  const [isRunning, setIsRunning] = useState(false);
  const [held, setHeld] = useState<Readonly<Record<string, FolderHeld>>>({ [NEW_APP]: first });
  const [startedWith, setStartedWith] = useState(first);
  const [hasNotifications, setHasNotifications] = useState(true);

  const flow: FolderFlow = {
    asks,
    publisher,
    isOpened,
    isRunning,
    hasNotifications,
    accessOf: (appId) => {
      const isNew = appId === NEW_APP;
      // An app that was never opened has no answer, and no section.
      const asked = isNew ? (isOpened ? asks : undefined) : SAMPLE_ASKS[appId];
      const now = held[appId] ?? allowedAll(asked);
      const change = (next: (from: FolderHeld) => FolderHeld) => setHeld((all) => ({ ...all, [appId]: next(all[appId] ?? allowedAll(asked)) }));
      // An app that asked for no folder has the section only to be given one.
      const askedFolders = asked === undefined || isEveryFolder(asked) ? [] : asked;
      const removed = askedFolders.filter((folder) => !now.folders.some((other) => other.name === folder.name));
      const canAdd = (isOpened || !isNew) && (offers === "any" || removed.length > 0);
      return {
        isShown: canAdd || now.isAll || now.folders.length > 0,
        folders: now.folders,
        isAllHeld: now.isAll,
        canAdd,
        // A folder the app asked to only read is given back so: it gets no more than it asks.
        offered: offers === "any" ? CHOOSABLE.map((folder) => askedFolders.find((other) => other.name === folder.name) ?? folder) : removed,
        isForNextStart: isNew && isRunning && JSON.stringify(now) !== JSON.stringify(startedWith),
        onAdd: (folder) => change((from) => withFolder(from, { name: folder.name, level: folder.level })),
        onRemove: (name) => change((from) => ({ ...from, folders: from.folders.filter((folder) => folder.name !== name) })),
        onRemoveAll: () => change((from) => ({ ...from, isAll: false })),
      };
    },
    onAnswer: (allowed, isNotifying) => {
      const answered = allowedAll(allowed.length ? allowed : undefined);
      setHeld((all) => ({ ...all, [NEW_APP]: answered }));
      setStartedWith(answered);
      setHasNotifications(isNotifying);
      setIsOpened(true);
      setIsRunning(true);
    },
    onStart: () => {
      setStartedWith(held[NEW_APP]!);
      setIsRunning(true);
    },
    onQuit: () => setIsRunning(false),
    onNotifications: setHasNotifications,
  };

  return (
    <FolderFlowContext.Provider value={flow}>
      <Fakes fakes={FAKES}>{children}</Fakes>
    </FolderFlowContext.Provider>
  );
};
