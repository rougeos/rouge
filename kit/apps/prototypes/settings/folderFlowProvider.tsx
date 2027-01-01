// The state the folder access round shares between the first-start dialog, the app's window and its
// page in Settings (T2891): one answer, in memory. What is under it sees the sample computer with the
// round's two apps, and reads and changes that answer through useFolderAccess and useSystem.
import { useContext, useState, type FC, type ReactNode } from "react";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { FOLDER_CASES, flowApps, NEW_APP, SECOND_APP, SAMPLE_ASKS, type FolderCaseId } from "./folderSamples.ts";
import { useFolderAccess, type FolderChoice } from "./useFolderAccess.ts";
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

//
// Props.
//

interface FolderFlowProviderProps {
  readonly folderCase: FolderCaseId;
  /** The app was opened before and allowed all folders, as it was asked for then. */
  readonly hasOlderYes: boolean;
  readonly children: ReactNode;
}

//
// Component.
//

export const FolderFlowProvider: FC<FolderFlowProviderProps> = props => {
  const { folderCase, hasOlderYes, children } = props;
  const [isOpened, setIsOpened] = useState(hasOlderYes);
  const [isRunning, setIsRunning] = useState(false);
  const [choice, setChoice] = useState<FolderChoice>(hasOlderYes ? "all" : "asked");
  const [startedWith, setStartedWith] = useState<FolderChoice>(choice);
  const [hasNotifications, setHasNotifications] = useState(true);
  const [second, setSecond] = useState<FolderChoice>("asked");

  const flow: FolderFlow = {
    asks: FOLDER_CASES[folderCase].asks,
    isOpened,
    isRunning,
    hasNotifications,
    accessOf: (appId) => {
      const isNew = appId === NEW_APP;
      const now = isNew ? choice : second;
      return {
        // An app that was never opened has no answer, and no row.
        asks: isNew ? (isOpened ? FOLDER_CASES[folderCase].asks : undefined) : SAMPLE_ASKS[appId],
        choice: isNew || appId === SECOND_APP ? now : "asked",
        isAllHeld: isNew && choice === "all",
        isForNextStart: isNew && isRunning && choice !== startedWith,
        onChoose: isNew ? setChoice : setSecond,
      };
    },
    onAnswer: (isAllowed, isNotifying) => {
      const answered = isAllowed ? "asked" : "off";
      setChoice(answered);
      setStartedWith(answered);
      setHasNotifications(isNotifying);
      setIsOpened(true);
      setIsRunning(true);
    },
    onStart: () => {
      setStartedWith(choice);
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
