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
import { ShortcutsHeader } from "./shortcutsHeader.tsx";
import type { AppCommand } from "./useAppCommands.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Types.
//

interface MenuPart {
  /** Undefined for the commands that no menu has. */
  readonly title: string | undefined;
  readonly commands: readonly AppCommand[];
}

//
// Functions.
//

function partsOf(commands: readonly AppCommand[]): readonly MenuPart[] {
  const byTitle = new Map<string | undefined, AppCommand[]>();
  for (const command of commands) {
    const [title] = command.place;
    byTitle.set(title, [...(byTitle.get(title) ?? []), command]);
  }
  return [...byTitle].map(([title, some]) => ({ title, commands: some }));
}

/** In two halves, none cut in the middle: the first is as tall as the second or taller by less than a
 *  part. A title counts as a row. */
function halvesOf(parts: readonly MenuPart[]): readonly (readonly MenuPart[])[] {
  const heights = parts.map(part => part.commands.length + 1);
  const all = heights.reduce((sum, h) => sum + h, 0);
  let above = 0;
  const end = parts.findIndex((_, i) => {
    above += heights[i]!;
    return above * 2 >= all;
  });
  return [parts.slice(0, end + 1), parts.slice(end + 1)];
}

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
  const parts = useMemo(() => partsOf(commands), [commands]);

  useLayoutEffect(() => {
    if (selectedId === undefined && scroller.current) {
      native.show(scroller.current, "start");
    } else if (selectedRow.current) {
      native.reveal(selectedRow.current);
    }
  }, [selectedId]);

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

  const partsIn = (some: readonly MenuPart[]) => some.map(part => (
    <Column key={part.title ?? ""} role="none">
      {part.title === undefined ? null : <ResultTitle>{part.title}</ResultTitle>}
      {part.commands.map(row)}
    </Column>
  ));

  const half = Math.ceil(desktopCommands.length / 2);

  return (
    <Scroller ref={scroller} testID={`${testID}-scroller`}>
      <Rows role="listbox" aria-label={t`Shortcuts`} testID={`${testID}-list`}>
        {app && commands.length > 0 ? (
          <ShortcutsHeader name={app.name} icon={<AppIcon icon={app.icon} size={22} standIn={<Icon icon={appWindow} size={18} />} />} />
        ) : null}
        {isSheet ? <Halves role="none">{halvesOf(parts).map((some, i) => <Half key={i} role="none">{partsIn(some)}</Half>)}</Halves> : partsIn(parts)}
        {desktopCommands.length > 0 ? (
          <DesktopPart role="none">
            <ShortcutsHeader name={t`Desktop`} icon={<Icon icon={monitor} size={18} />} />
            {isSheet ? (
              <Halves role="none">
                <Half role="none">{desktopCommands.slice(0, half).map(row)}</Half>
                <Half role="none">{desktopCommands.slice(half).map(row)}</Half>
              </Halves>
            ) : desktopCommands.map(row)}
          </DesktopPart>
        ) : null}
      </Rows>
    </Scroller>
  );
};
