// The round's whole flow on one screen (T2891): the dock prototype's desktop, Photos that was never
// opened, its first-start dialog, its window, and Settings with the page for it.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { FIRST_CHOICES } from "../dock/dock-choices.ts";
import { BAR_H, SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { DockDesktop } from "../dock/dockDesktop.tsx";
import { FolderFlowContext } from "./folder-flow-context.ts";
import { FolderQuestion } from "./folderQuestion.tsx";
import { Settings } from "./settings.tsx";
import { useFolderDesktop } from "./useFolderDesktop.ts";

//
// Constants.
//

const SETTINGS_W = 820, SETTINGS_H = 660;

//
// Style.
//

const Screen = tiwi.view`
  relative
`;

const SettingsPlace = tiwi.view`
  absolute
`;

const Over = tiwi.view`
  absolute
  flex
  flex-col
  items-center
  justify-center
`;

//
// Component.
//

export const FolderDesktop: FC = () => {
  const flow = useContext(FolderFlowContext);
  const { dock, isAsking, isSettingsOpen, onCloseSettings, onAnswer, onRefuse } = useFolderDesktop();

  return (
    <Screen role="none" style={{ w: SCREEN_W, h: SCREEN_H }}>
      <DockDesktop choices={FIRST_CHOICES} state={dock} onChange={() => {}} />
      {isSettingsOpen ? (
        <SettingsPlace role="none" style={{ abs: [SCREEN_W - SETTINGS_W - 60, BAR_H + 24], w: SETTINGS_W, h: SETTINGS_H }}>
          <Settings structure="rooms" width={SETTINGS_W} height={SETTINGS_H} testID="folder-settings" onClose={onCloseSettings}
            onValueChange={(id, value) => { if (id === "app.notifications@photos") { flow.onNotifications(value === true); } }} />
        </SettingsPlace>
      ) : null}
      {isAsking ? (
        // Nothing behind takes a press while it asks.
        <Over role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: SCREEN_H - BAR_H }} takesPointer>
          <FolderQuestion asks={flow.asks} publisher={flow.publisher} onAnswer={onAnswer} onRefuse={onRefuse} />
        </Over>
      ) : null}
    </Screen>
  );
};
