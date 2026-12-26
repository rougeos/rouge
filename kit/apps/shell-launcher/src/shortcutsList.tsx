// The shortcuts of the app in front, under the titles of its menus and in their order, then the
// desktop's. With nothing typed they are a sheet to read, in two columns: the first half of the app's,
// then the second. What a text finds is a list in one column, as the launcher's. It scrolls, and
// follows the selected one.
import { useLayoutEffect, useMemo, useRef, type FC } from "react";
import { AppIcon, Column, Icon, Row } from "@rouge-kit/components";
import { appWindow, monitor } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CommandRow } from "./commandRow.tsx";
import { ResultTitle } from "./resultTitle.tsx";
import { groupsOf, sheetOf, type MenuGroup } from "./sheetKeys.ts";
import { ShortcutsHeader } from "./shortcutsHeader.tsx";
import type { AppCommand } from "./useAppCommands.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface ShortcutsListProps {
  readonly app: LauncherApp | undefined;
  readonly commands: readonly AppCommand[];
  readonly desktopCommands: readonly AppCommand[];
  readonly isSheet: boolean;
  readonly selectedId: string | undefined;
  readonly testID: string;
  readonly onRun: (command: AppCommand) => void;
}

//
// Style.
//

const Scroller = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Rows = tiwi(Column)`
  px-1.5
  py-1.5
`;

const DesktopPart = tiwi(Column)`
  pt-2
`;

const Halves = tiwi(Row)`
  items-start
  gap-2
`;

const Half = tiwi(Column)`
  grow
  w-0
`;

//
// Component.
//

export const ShortcutsList: FC<ShortcutsListProps> = props => {
  const { app, commands, desktopCommands, isSheet, selectedId, testID, onRun } = props;
  const scroller = useRef<HostNode>(null);
  const selectedRow = useRef<HostNode>(null);
  const sheet = useMemo(() => sheetOf(commands, desktopCommands), [commands, desktopCommands]);

  // The first row of a column has its titles over it: with it selected, the list shows its start.
  const tops = isSheet ? sheet.app.map(([group]) => group?.commands[0]?.id) : [(commands[0] ?? desktopCommands[0])?.id];
  const isAtStart = selectedId === undefined || tops.includes(selectedId);

  useLayoutEffect(() => {
    if (isAtStart && scroller.current) {
      native.show(scroller.current, "start");
    } else if (selectedRow.current) {
      native.reveal(selectedRow.current);
    }
  }, [selectedId, isAtStart]);

  const row = (command: AppCommand) => (
    <CommandRow
      key={command.id}
      command={command}
      app={undefined}
      isSelected={command.id === selectedId}
      rowRef={command.id === selectedId ? selectedRow : undefined}
      testID={testID}
      onRun={onRun}
    />
  );

  const groupsIn = (some: readonly MenuGroup[]) => some.map(part => (
    <Column key={part.title ?? ""} role="none">
      {part.title === undefined ? null : <ResultTitle>{part.title}</ResultTitle>}
      {part.commands.map(row)}
    </Column>
  ));

  return (
    <Scroller ref={scroller} testID={`${testID}-scroller`}>
      <Rows role="listbox" aria-label={t`Shortcuts`} testID={`${testID}-list`}>
        {app && commands.length > 0 ? (
          <ShortcutsHeader name={app.name} icon={<AppIcon icon={app.icon} size={22} standIn={<Icon icon={appWindow} size={18} />} />} />
        ) : null}
        {isSheet ? <Halves role="none">{sheet.app.map((some, i) => <Half key={i} role="none">{groupsIn(some)}</Half>)}</Halves> : groupsIn(groupsOf(commands))}
        {desktopCommands.length > 0 ? (
          <DesktopPart role="none">
            <ShortcutsHeader name={t`Desktop`} icon={<Icon icon={monitor} size={18} />} />
            {isSheet ? (
              <Halves role="none">{sheet.desktop.map((some, i) => <Half key={i} role="none">{some.map(row)}</Half>)}</Halves>
            ) : desktopCommands.map(row)}
          </DesktopPart>
        ) : null}
      </Rows>
    </Scroller>
  );
};
