// Every shortcut that works now: those of the app in front, then the desktop's own (T741). The same
// plate and field as the launcher's, opened by a key of its own.
//
// - Nothing typed: a sheet of all of them, under the titles of the app's menus, in two columns.
//   Nothing is selected. The four arrows move over it (sheetKeys.ts).
// - Typed: a list of those whose name it finds, in the same order. The first one that can run is
//   selected.
//   Up and Down move between those that can run; Left, Right, Home and End are the caret's. Return or a press runs the one, and the panel goes.
//   Escape takes the text away, then the panel. As in the launcher the app's are those that it had said by the last
//   letter, and they go at once when they can run no more: then nothing is selected until the next key.
//
// The launcher's key turns the panel into the launcher. Its own key puts it away, as it opened it. On our
// desktop both are the compositor's.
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
import { moveInSheet, sheetOf, type SheetKey } from "./sheetKeys.ts";
import { ShortcutsList } from "./shortcutsList.tsx";
import { LAUNCHER_COMMAND, useAppCommands, type AppCommand, type FrontCommands } from "./useAppCommands.ts";

//
// Types.
//

interface PanelState {
  readonly text: string;
  readonly selectedId: string | undefined;
  /** The commands of the app in front as they were at the last letter. */
  readonly front: FrontCommands | undefined;
}

//
// Constants.
//

const START: PanelState = { text: "", selectedId: undefined, front: undefined };
/** The launcher's key, Space with the shortcut modifier, as the field names it. */
const LAUNCHER_KEY = "Mod+ ";
const LIST_KEYS = ["ArrowDown", "ArrowUp", "Enter", "Escape", LAUNCHER_KEY];
const SHEET_KEYS = [...LIST_KEYS, "ArrowLeft", "ArrowRight"];

const NOBODY = { app: undefined, commands: [] };

const hasShortcut = (command: AppCommand) => command.shortcut !== undefined;

//
// Props.
//

interface ShortcutsPanelProps {
  readonly testID: string;
  readonly onClose: () => void;
  /** Turns the panel back into the launcher. */
  readonly onSwitch: () => void;
}

//
// Component.
//

export const ShortcutsPanel: FC<ShortcutsPanelProps> = props => {
  const { testID, onClose, onSwitch } = props;
  const { front, desktopCommands, run } = useAppCommands();
  const [state, setState] = useState(START);

  const { text } = state;
  const isTyped = text.trim() !== "";
  const { app, commands } = (isTyped ? front && state.front : front) ?? NOBODY;
  const foldedCommands = useMemo(() => foldNames(commands.filter(hasShortcut)), [commands]);
  const foldedDesktop = useMemo(() => foldNames(desktopCommands.filter(hasShortcut)), [desktopCommands]);
  const ofApp = useMemo(() => filterNames(foldedCommands, text), [foldedCommands, text]);
  const ofDesktop = useMemo(() => filterNames(foldedDesktop, text), [foldedDesktop, text]);
  const list = useMemo(() => [...ofApp, ...ofDesktop].filter(command => !command.isDisabled), [ofApp, ofDesktop]);
  const found = list.findIndex(command => command.id === state.selectedId);
  const isFirstMeant = isTyped && list.length > 0 && state.selectedId === undefined && (front !== undefined || !state.front);
  const selected = isFirstMeant ? 0 : found;

  const sheet = useMemo(() => sheetOf(ofApp, ofDesktop), [ofApp, ofDesktop]);

  // What was last drawn, for the keys.
  const drawn = useRef({ list, sheet, selected, text, isTyped });
  useLayoutEffect(() => {
    drawn.current = { list, sheet, selected, text, isTyped };
  });

  const runCommand = (command: AppCommand) => {
    if (command.id !== LAUNCHER_COMMAND) {
      onClose();
    }
    run(command);
  };

  const onKey = (e: KeyDownEvent) => {
    const now = drawn.current;
    if (e.cmd && e.key === " ") {
      onSwitch();
      return;
    }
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
    const to = now.isTyped
      ? now.list[Math.max(0, Math.min(now.list.length - 1, now.selected + (e.key === "ArrowDown" ? 1 : -1)))]?.id
      : moveInSheet(now.sheet, now.list[now.selected]?.id, e.key as SheetKey);
    setState(s => ({ ...s, selectedId: to }));
  };

  return (
    <LauncherPlate
      label={t`Shortcuts`}
      field={
        <LauncherField
          text={text}
          placeholder={t`Search Shortcuts`}
          keys={isTyped ? LIST_KEYS : SHEET_KEYS}
          activeID={list[selected] && `${testID}-command-${list[selected].id}`}
          view="shortcuts"
          testID={`${testID}-field`}
          onChangeText={typed => setState({ ...START, text: typed, front })}
          onKey={onKey}
          onSwitch={onSwitch}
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
