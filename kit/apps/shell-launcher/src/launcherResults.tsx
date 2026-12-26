// What the typed text finds: the apps, then the commands of the app in front, never more than a
// screenful (launcherPanel.tsx), so they are plain rows. The focus stays in the field.
import type { FC } from "react";
import { AppIcon, Column, Icon } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { CommandRow } from "./commandRow.tsx";
import { ICON_SIZE } from "./iconSize.ts";
import { ResultRow } from "./resultRow.tsx";
import { ResultTitle } from "./resultTitle.tsx";
import type { AppCommand } from "./useAppCommands.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface LauncherResultsProps {
  readonly apps: readonly LauncherApp[];
  /** The app in front, whose commands these are. */
  readonly commandsApp: LauncherApp | undefined;
  readonly commands: readonly AppCommand[];
  /** The selected one's place, the commands after the apps. */
  readonly selected: number;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
  readonly onRun: (command: AppCommand) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  px-1.5
  py-1.5
`;

const Name = tiwi.text`
  grow
  w-0
  text-sm
  truncate
`;

//
// Component.
//

export const LauncherResults: FC<LauncherResultsProps> = props => {
  const { apps, commandsApp, commands, selected, testID, onOpen, onRun } = props;

  return (
    <Layout role="listbox" aria-label={t`Results`} testID={`${testID}-results`}>
      {apps.length > 0 ? <ResultTitle><Tr>Apps</Tr></ResultTitle> : null}
      {apps.map((app, i) => (
        <ResultRow key={app.id} label={app.name} size="regular" isSelected={i === selected} testID={`${testID}-${app.id}`} onPress={() => onOpen(app)}>
          <AppIcon icon={app.icon} size={22} decodedSize={ICON_SIZE} standIn={<Icon icon={appWindow} size={18} />} />
          <Name role="none">{app.name}</Name>
        </ResultRow>
      ))}
      {commandsApp && commands.length > 0 ? <ResultTitle><Tr>In {commandsApp.name}</Tr></ResultTitle> : null}
      {commands.map((command, i) => (
        <CommandRow key={command.id} command={command} app={commandsApp} isSelected={apps.length + i === selected} testID={testID} onRun={onRun} />
      ))}
    </Layout>
  );
};
