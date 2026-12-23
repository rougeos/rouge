// One command of an app. In the launcher it says whose it is and where it is in the menus, so that the
// next time it is found there. In the list of shortcuts both are over it already.
//
// At its end is its shortcut. In the launcher one that has a check shows that instead, as in a menu
// (menuList.tsx: never both on a row); the list of shortcuts is there for the keys, and shows them.
import type { FC, RefObject } from "react";
import { AppIcon, Icon } from "@rouge-kit/components";
import { formatShortcut } from "@rouge-kit/commands";
import { appWindow, check } from "@rouge-kit/icons";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ResultRow } from "./resultRow.tsx";
import type { AppCommand } from "./useAppCommands.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface CommandRowProps {
  readonly command: AppCommand;
  /** In the launcher: whose it is. */
  readonly app: LauncherApp | undefined;
  readonly isSelected: boolean;
  readonly rowRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onRun: (command: AppCommand) => void;
}

//
// Style.
//

const Name = tiwi.text`
  min-w-0
  text-sm
  truncate
`;

const Place = tiwi.text`
  grow
  w-0
  text-sm
  text-secondary
  truncate

  ${{
    selected: "text-accent-ink",
  }}
`;

const Keys = tiwi.text`
  shrink-0
  text-sm
  text-secondary

  ${{
    selected: "text-accent-ink",
  }}
`;

//
// Component.
//

export const CommandRow: FC<CommandRowProps> = props => {
  const { command, app, isSelected, rowRef, testID, onRun } = props;
  const { name, place, shortcut, isChecked, isDisabled } = command;

  return (
    <ResultRow
      label={name}
      size={app ? "regular" : "compact"}
      isSelected={isSelected}
      isDisabled={isDisabled}
      rowRef={rowRef}
      testID={`${testID}-command-${command.id}`}
      onPress={() => onRun(command)}
    >
      {app ? <AppIcon icon={app.icon} size={22} standIn={<Icon icon={appWindow} size={18} />} /> : null}
      <Name role="none">{name}</Name>
      <Place role="none" $selected={isSelected}>{app ? place.join(" › ") : ""}</Place>
      {app && isChecked ? <Icon icon={check} size={16} /> : null}
      {shortcut && !(app && isChecked !== undefined) ? <Keys role="none" $selected={isSelected}>{formatShortcut(shortcut)}</Keys> : null}
    </ResultRow>
  );
};
