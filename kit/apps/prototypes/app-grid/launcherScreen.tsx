// A whole screen of the desktop prototype with the app grid launcher over it (T204): the menu
// bar, the dock with the Apps button at its start, the windows behind (or none, for the cases,
// which are many and need only the bar, the dock and the wallpaper), and one candidate, open or
// not. Optionally the screen's rounded corners (docs/screen-corners.md).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Desktop } from "../desktop/desktop.tsx";
import { ScreenMask } from "../desktop/screenMask.tsx";
import type { CornerChoice } from "../desktop/screen-corners.ts";
import type { AppSet, LauncherApp } from "./apps.ts";
import { AppLauncher } from "./appLauncher.tsx";
import { AppListLauncher } from "./appListLauncher.tsx";
import { AppsDockButton } from "./appsDockButton.tsx";

//
// Types.
//

/** A: the full-screen grid; B: the panel over the dock; C: the overview; D: the list. */
export type LauncherDesign = "full" | "panel" | "overview" | "list";

//
// Props.
//

interface LauncherScreenProps {
  readonly design: LauncherDesign;
  readonly set: AppSet;
  readonly isOpen: boolean;
  readonly hasWindows?: boolean;
  readonly showsPointer?: boolean;
  readonly corners?: CornerChoice;
  readonly initialQuery?: string;
  readonly initialSelected?: number;
  readonly initialFolder?: string;
  readonly testID: string;
  readonly onToggle: (isOpen: boolean) => void;
  readonly onOpen: (app: LauncherApp) => void;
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

const Layer = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const LauncherScreen: FC<LauncherScreenProps> = props => {
  const { design, set, isOpen, hasWindows, showsPointer, corners = "square", initialQuery, initialSelected, initialFolder, testID, onToggle, onOpen } = props;
  const launcher = design === "list" ? (
    <AppListLauncher set={set} initialQuery={initialQuery} testID={`${testID}-launcher`} onOpen={onOpen} onClose={() => onToggle(false)} />
  ) : (
    <AppLauncher
      design={design}
      set={set}
      showsPointer={showsPointer}
      initialQuery={initialQuery}
      initialSelected={initialSelected}
      initialFolder={initialFolder}
      testID={`${testID}-launcher`}
      onOpen={onOpen}
      onClose={() => onToggle(false)}
    />
  );

  return (
    <Screen role="none">
      <ScreenMask corner={corners} w={1440} h={900}>
        <Layer role="none">
          <Desktop
            layout="bar-and-dock"
            initialFocus={hasWindows ? "messages" : null}
            showsFocusedOnly={!hasWindows}
            dockStart={<AppsDockButton isOpen={isOpen} testID={`${testID}-apps`} onPress={() => onToggle(!isOpen)} />}
            testID={`${testID}-desktop`}
          />
          {isOpen ? launcher : null}
        </Layer>
      </ScreenMask>
    </Screen>
  );
};
