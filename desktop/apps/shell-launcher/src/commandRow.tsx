// One command of an app. In the launcher it says whose it is and where it is in the menus, so that the
// next time it is found there, and is not taken for an app. In the list of shortcuts both are over it already.
//
// At its end is its shortcut, always: both places teach it. In the launcher one that is on has its
// check before the shortcut: a menu never shows both on a row (menuList.tsx), but this row has the room.
//
// One that cannot run now takes the one color of what cannot be used (T862),
// its name and its keys alike.
import type { FC, RefObject } from "react";
import { AppIcon, Icon } from "@rouge-kit/components";
import { formatShortcut, KEY_WORDS } from "@rouge-kit/commands";
import { check } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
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

  ${{
    disabled: "text-disabled",
  }}
`;

const Place = tiwi.text`
  grow
  w-0
  text-sm
  text-secondary-material
  truncate

  ${{
    selected: "text-accent-ink",
  }}
`;

const Keys = tiwi.text`
  shrink-0
  text-sm
  text-secondary-material

  ${{
    selected: "text-accent-ink",
    disabled: "text-disabled",
  }}
`;

//
// Component.
//

export const CommandRow: FC<CommandRowProps> = props => {
  const { command, app, isSelected, rowRef, testID, onRun } = props;
  const { name, isChecked, isDisabled } = command;
  const place = command.place.join(" › ");
  const written = command.shortcut && formatShortcut(command.shortcut);
  // What is heard calls the key what the desktop calls it, however it is written on the row.
  const keys = written?.replaceAll(String(KEY_WORDS.Super), String(t({ context: "key" })`Command`));
  const inMenus = place && keys ? t`${place}, ${keys}` : place || keys;
  const inApp = app && t`In ${app.name}`;
  // (`aria-checked` of an option says that it is the selected one.)
  const where = app && inMenus ? t`In ${app.name}, ${inMenus}` : inApp ?? inMenus;

  return (
    <ResultRow
      label={name}
      description={isChecked && where ? t`On, ${where}` : where}
      size={app ? "regular" : "compact"}
      isSelected={isSelected}
      isDisabled={isDisabled}
      rowRef={rowRef}
      testID={`${testID}-command-${command.id}`}
      onPress={() => onRun(command)}
    >
      {app ? <AppIcon icon={app.icon} size={22} /> : null}
      <Name role="none" $disabled={isDisabled}>{name}</Name>
      <Place role="none" $selected={isSelected}>{app ? place || inApp : ""}</Place>
      {app && isChecked ? <Icon icon={check} size={16} /> : null}
      {written ? <Keys role="none" $selected={isSelected} $disabled={isDisabled}>{written}</Keys> : null}
    </ResultRow>
  );
};
