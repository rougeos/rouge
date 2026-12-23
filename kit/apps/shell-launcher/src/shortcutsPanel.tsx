// Every shortcut that works now: those of the app in front, then the desktop's own (T741). The same
// plate and field as the launcher's, opened by a key of its own.
//
// - Nothing typed: a sheet of all of them, under the titles of the app's menus. Nothing is selected.
// - Typed: a list of those whose name it finds, in the same order. The first one that can run is
//   selected.
// - Up and Down move between those that can run. Return or a press runs the one, and the panel goes.
//   Escape takes the text away, then the panel.
//
// A command that cannot run now is there too, dimmed: the list is what the keys are, not what they do
// this moment. One that has no shortcut is found by the launcher.
import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { t } from "@rouge-kit/intl";
import type { KeyDownEvent } from "@rouge-kit/react";
import { LauncherField } from "./launcherField.tsx";
import { LauncherPlate } from "./launcherPlate.tsx";
import { NoResults } from "./noResults.tsx";
import { filterNames, foldNames } from "./rankNames.ts";
import { ShortcutsList } from "./shortcutsList.tsx";
import { useAppCommands, type AppCommand } from "./useAppCommands.ts";

//
// Types.
//

interface PanelState {
  readonly text: string;
  readonly selectedId: string | undefined;
}

//
// Constants.
//

const START: PanelState = { text: "", selectedId: undefined };
const KEYS = ["ArrowDown", "ArrowUp", "Enter", "Escape"];

const hasShortcut = (command: AppCommand) => command.shortcut !== undefined;

//
// Props.
//

interface ShortcutsPanelProps {
  /** How many times the panel went off the screen: each time it starts afresh. */
  readonly closings: number;
  readonly testID: string;
  readonly onClose: () => void;
}

//
// Component.
//

export const ShortcutsPanel: FC<ShortcutsPanelProps> = props => {
  const { closings, testID, onClose } = props;
  const { app, commands, desktopCommands, run } = useAppCommands();
  const [state, setState] = useState(START);

  useLayoutEffect(() => setState(START), [closings]);

  const { text } = state;
  const foldedCommands = useMemo(() => foldNames(commands.filter(hasShortcut)), [commands]);
  const foldedDesktop = useMemo(() => foldNames(desktopCommands.filter(hasShortcut)), [desktopCommands]);
  const ofApp = useMemo(() => filterNames(foldedCommands, text), [foldedCommands, text]);
  const ofDesktop = useMemo(() => filterNames(foldedDesktop, text), [foldedDesktop, text]);
  const list = useMemo(() => [...ofApp, ...ofDesktop].filter(command => !command.isDisabled), [ofApp, ofDesktop]);
  const found = list.findIndex(command => command.id === state.selectedId);
  const isTyped = text.trim() !== "";
  const selected = isTyped && list.length > 0 ? Math.max(0, found) : found;

  // What was last drawn, for the keys.
  const drawn = useRef({ list, selected, text });
  useLayoutEffect(() => {
    drawn.current = { list, selected, text };
  });

  const runCommand = (command: AppCommand) => {
    onClose();
    run(command);
  };

  const onKey = (e: KeyDownEvent) => {
    const now = drawn.current;
    if (e.key === "Escape") {
      if (now.text === "") {
        onClose();
      } else {
        setState(START);
      }
      return;
    }
    if (e.key === "Enter") {
      const command = now.list[now.selected];
      if (command) {
        runCommand(command);
      }
      return;
    }
    const to = Math.max(0, Math.min(now.list.length - 1, now.selected + (e.key === "ArrowDown" ? 1 : -1)));
    setState(s => ({ ...s, selectedId: now.list[to]?.id }));
  };

  return (
    <LauncherPlate
      label={t`Shortcuts`}
      field={
        <LauncherField
          text={text}
          placeholder={t`Search Shortcuts`}
          keys={KEYS}
          activeID={list[selected] && `${testID}-command-${list[selected].id}`}
          testID={`${testID}-field`}
          onChangeText={typed => setState({ ...START, text: typed })}
          onKey={onKey}
        />
      }
      testID={testID}
    >
      {ofApp.length + ofDesktop.length > 0 ? (
        <ShortcutsList
          app={app}
          commands={ofApp}
          desktopCommands={ofDesktop}
          isSheet={!isTyped}
          selectedId={list[selected]?.id}
          testID={testID}
          onRun={runCommand}
        />
      ) : (
        <NoResults testID={`${testID}-none`} />
      )}
    </LauncherPlate>
  );
};
