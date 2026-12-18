// A whole screen of the desktop prototype with the combined launcher over it (T219): the menu bar,
// the dock with the Apps button at its start (or no dock: a dock that hides itself, while hidden),
// the Files window behind (or none, for the cases; not Messages, whose thread lays out again when
// a field takes the focus in the entry's first frame, kit/design/launcher.md), and the launcher, open or not, above the dock or in
// the middle of the screen.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { OpenAction } from "../launcher/useLauncher.ts";
import { Desktop } from "../desktop/desktop.tsx";
import type { AppSet } from "./apps.ts";
import { AppsDockButton } from "./appsDockButton.tsx";
import { CombinedLauncher, type CombinedPlace } from "./combinedLauncher.tsx";

//
// Props.
//

interface CombinedScreenProps {
  readonly set: AppSet;
  readonly place: CombinedPlace;
  readonly hasDock: boolean;
  readonly isOpen: boolean;
  readonly hasWindows?: boolean;
  readonly shouldSelectFirst?: boolean;
  readonly fileDelayMs: number;
  readonly isLive?: boolean;
  readonly initialQuery?: string;
  readonly initialSelected?: number;
  readonly initialFolder?: string;
  readonly testID: string;
  /** The dock's Apps button was pressed. */
  readonly onDockButton: () => void;
  readonly onClose: () => void;
  readonly onOpen: (name: string, action: OpenAction) => void;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

//
// Component.
//

export const CombinedScreen: FC<CombinedScreenProps> = props => {
  const {
    set, place, hasDock, isOpen, hasWindows, shouldSelectFirst, fileDelayMs, isLive, initialQuery, initialSelected, initialFolder, testID,
    onDockButton, onClose, onOpen,
  } = props;

  return (
    <Screen role="none">
      <Desktop
        layout="bar-and-dock"
        initialFocus={hasWindows ? "files" : null}
        showsFocusedOnly
        hasDock={hasDock}
        dockStart={<AppsDockButton isOpen={isOpen} testID={`${testID}-apps`} onPress={onDockButton} />}
        testID={`${testID}-desktop`}
      />
      {isOpen ? (
        <CombinedLauncher
          set={set}
          place={place}
          shouldSelectFirst={shouldSelectFirst}
          fileDelayMs={fileDelayMs}
          isLive={isLive}
          initialQuery={initialQuery}
          initialSelected={initialSelected}
          initialFolder={initialFolder}
          testID={`${testID}-launcher`}
          onOpen={onOpen}
          onClose={onClose}
        />
      ) : null}
    </Screen>
  );
};
