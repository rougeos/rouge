// The list of shortcuts: the app's under the titles of its menus, in their order, then the desktop's.
// It scrolls, and follows the selected one.
import { useLayoutEffect, useMemo, useRef, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CommandRow } from "./commandRow.tsx";
import { ResultTitle } from "./resultTitle.tsx";
import type { AppCommand } from "./useAppCommands.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface ShortcutsListProps {
  readonly app: LauncherApp | undefined;
  readonly commands: readonly AppCommand[];
  readonly desktopCommands: readonly AppCommand[];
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
  pt-1.5
  pb-3
`;

//
// Component.
//

export const ShortcutsList: FC<ShortcutsListProps> = props => {
  const { app, commands, desktopCommands, selectedId, testID, onRun } = props;
  const scroller = useRef<HostNode>(null);
  const selectedRow = useRef<HostNode>(null);

  // One that no menu has is under the app's own name.
  const menus = useMemo(() => {
    const byTitle = new Map<string, AppCommand[]>();
    for (const command of commands) {
      const title = command.place[0] ?? app?.name ?? "";
      byTitle.set(title, [...(byTitle.get(title) ?? []), command]);
    }
    return [...byTitle];
  }, [app, commands]);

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

  return (
    <Scroller ref={scroller} testID={`${testID}-scroller`}>
      <Rows role="listbox" aria-label={t`Shortcuts`} testID={`${testID}-list`}>
        {menus.map(([title, some]) => (
          <Column key={title} role="none">
            <ResultTitle>{title}</ResultTitle>
            {some.map(row)}
          </Column>
        ))}
        {desktopCommands.length > 0 ? <ResultTitle><Tr>Desktop</Tr></ResultTitle> : null}
        {desktopCommands.map(row)}
      </Rows>
    </Scroller>
  );
};
