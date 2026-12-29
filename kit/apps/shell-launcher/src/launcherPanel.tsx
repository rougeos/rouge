// The launcher's panel (D99, kit/design/app-grid.md, section 9): a large field over the apps. With
// nothing typed they are a grid, a page of 5 by 4 at a time; with a text, the list of those it finds,
// under them the answer where the text is a sum or a conversion (T143, sums.ts), and under that the
// commands of the app in front that it finds and that can run (T741).
// The panel is as large with either, so that it never changes under the eye.
//
// The field has the keyboard for as long as the panel is there. What is selected in the grid or the
// list is drawn, not focused:
// - Nothing typed: nothing is selected, and Return does nothing, so that a Return meant for something
//   else starts no app. The arrows go into the grid (gridKeys.ts).
// - Typed: the first one found is selected. Up and Down move; Left, Right, Home and End are the
//   caret's.
// - Return or a press starts the app or runs the command, and the panel goes. On the answer it copies it,
//   and the panel stays and says so. Escape takes the text away, then the panel.
//
// The key of the list of shortcuts turns the panel into that list. The launcher's own key puts the panel
// away. On our desktop both are the compositor's.
//
// The keys act on what is on the screen (D175): they read what was last drawn. Once the person has
// moved the selection, the list stays as it is until the text changes or the panel goes: an app that
// is installed meanwhile waits, and one that is removed stays. The commands are those that the app in
// front had said by the last letter: one that answers late is there from the next one on, and nothing waits
// for it. They go at once when they can run no more, as its window is not in front or has other menus: they are the
// last in the list, so nothing else moves. If the person had selected one of them, nothing is selected then, and
// Return does nothing.
import { useContext, useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { Tr, languageTag, t, useLocale } from "@rouge-kit/intl";
import { Column } from "@rouge-kit/components";
import { addWindowSignalListener, SurfaceContext, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AppGrid } from "./appGrid.tsx";
import { GRID_KEYS, PER_PAGE, moveInGrid, pageCount, type GridKey } from "./gridKeys.ts";
import { LauncherField } from "./launcherField.tsx";
import { LauncherPlate } from "./launcherPlate.tsx";
import { LauncherResults } from "./launcherResults.tsx";
import { NoResults } from "./noResults.tsx";
import { PageDots } from "./pageDots.tsx";
import { foldNames, rankBoth } from "./rankNames.ts";
import { answerTo, type Answer } from "./sums.ts";
import { useAppCommands, type AppCommand, type FrontCommands } from "./useAppCommands.ts";
import { useCopyAnswer } from "./useCopyAnswer.ts";
import { useIconsAhead } from "./useIconsAhead.ts";
import { useLauncherApps, type LauncherApp } from "./useLauncherApps.ts";

//
// Types.
//

/** One of the apps, the answer to the text, or one of the commands of the app in front. */
type Result =
  | { readonly id: string; readonly app: LauncherApp }
  | { readonly id: string; readonly answer: Answer }
  | { readonly id: string; readonly command: AppCommand };

interface PanelState {
  readonly text: string;
  readonly page: number;
  readonly selectedId: string | undefined;
  /** The apps as they were when the person moved the selection. */
  readonly held: readonly LauncherApp[] | undefined;
  /** The commands of the app in front as they were at the last letter. */
  readonly front: FrontCommands | undefined;
}

//
// Constants.
//

const START: PanelState = { text: "", page: 0, selectedId: undefined, held: undefined, front: undefined };
const NO_APPS: readonly LauncherApp[] = [];
const NO_COMMANDS: readonly AppCommand[] = [];

/** A screenful. */
const MOST_RESULTS = 11;

/** The list of shortcuts' own key: taken by the field, which would otherwise keep it. */
const SHORTCUTS_KEY = "Mod+?";
const LIST_KEYS = ["ArrowDown", "ArrowUp", "Enter", "Escape", SHORTCUTS_KEY];
const ALL_KEYS = ["Enter", "Escape", SHORTCUTS_KEY, ...GRID_KEYS];

//
// Props.
//

interface LauncherPanelProps {
  readonly testID: string;
  readonly onClose: () => void;
  /** Turns the panel into the list of shortcuts. Undefined where there is none. */
  readonly onSwitch?: () => void;
}

//
// Style.
//

const Pages = tiwi(Column)`
  grow
  w-full
  items-center
  gap-3
  pt-4

  ${{
    noticed: `
      gap-0
      pt-0
    `,
  }}
`;

// As tall as the room over the grid and the one under it, which it takes: nothing else moves by more
// than 12 pt.
const Notice = tiwi.text`
  h-7
  max-w-[512px]
  text-sm
  leading-7
  text-danger
  truncate
`;

//
// Component.
//

export const LauncherPanel: FC<LauncherPanelProps> = props => {
  const { testID, onClose, onSwitch } = props;
  const { apps: installed, failed, start } = useLauncherApps();
  useIconsAhead(installed);
  const { language } = useLocale();
  const { copied, copy } = useCopyAnswer();
  const { front, run } = useAppCommands();
  const [state, setState] = useState(START);

  // It starts afresh as its surface loses the keyboard, which it does each time it goes off the screen.
  // That word comes after the last letters typed; the feed's "closed" can be here before them.
  // Opened again and typed into in that very moment, the old letters can still stand before the new ones: the
  // field keeps an edit that is newer than the value it is sent. Nobody's fingers are that fast.
  const surface = useContext(SurfaceContext);
  useLayoutEffect(
    () => (surface ? addWindowSignalListener(({ kind }) => kind === "blur" && setState(START), surface) : undefined),
    [surface],
  );

  const { text, held } = state;
  const isTyped = text.trim() !== "";
  const apps = held ?? installed ?? NO_APPS;
  const foldedApps = useMemo(() => foldNames(apps), [apps]);
  const shownFront = front && state.front;
  const commands = shownFront?.commands ?? NO_COMMANDS;
  const foldedCommands = useMemo(() => foldNames(commands.filter(command => !command.isDisabled)), [commands]);
  // In the same picture as the letter: it is a few microseconds of reading the text.
  const answer = useMemo(() => answerTo(text, languageTag(language)), [text, language]);
  const [foundApps, foundCommands] = useMemo(
    // (The answer and its title take the room of two rows.)
    () => (isTyped ? rankBoth(foldedApps, foldedCommands, text, MOST_RESULTS - (answer ? 2 : 0)) : [apps, []]),
    [answer, apps, foldedApps, foldedCommands, isTyped, text],
  );
  const list = useMemo<readonly Result[]>(
    () => [
      ...foundApps.map(app => ({ id: app.id, app })),
      ...(answer ? [{ id: "answer", answer }] : []),
      ...foundCommands.map(command => ({ id: `command-${command.id}`, command })),
    ],
    [answer, foundApps, foundCommands],
  );
  const found = list.findIndex(result => result.id === state.selectedId);
  const selected = isTyped && list.length > 0 && state.selectedId === undefined ? 0 : found;
  const page = Math.min(state.page, pageCount(list.length) - 1);

  // What was last drawn, for the keys.
  const drawn = useRef({ apps, list, selected, page, text, isTyped });
  useLayoutEffect(() => {
    drawn.current = { apps, list, selected, page, text, isTyped };
  });

  const open = (app: LauncherApp) => {
    start(app);
    onClose();
  };
  const runCommand = (command: AppCommand) => {
    onClose();
    run(command);
  };

  const onKey = (e: KeyDownEvent) => {
    const now = drawn.current;
    if (e.cmd && e.key === "?") {
      onSwitch?.();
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
      const result = now.list[now.selected];
      if (result && "app" in result) {
        open(result.app);
      } else if (result && "answer" in result) {
        copy(result.answer);
      } else if (result) {
        runCommand(result.command);
      }
      return;
    }
    if (!now.isTyped && now.selected < 0 && (e.key === "PageUp" || e.key === "PageDown")) {
      const to = now.page + (e.key === "PageDown" ? 1 : -1);
      setState(s => ({ ...s, page: Math.max(0, Math.min(pageCount(now.list.length) - 1, to)) }));
      return;
    }
    const to = now.isTyped
      ? Math.max(0, Math.min(now.list.length - 1, now.selected + (e.key === "ArrowDown" ? 1 : -1)))
      : moveInGrid(now.selected, e.key as GridKey, now.list.length, now.page);
    setState(s => ({
      ...s,
      selectedId: now.list[to]?.id,
      page: now.isTyped ? 0 : to < 0 ? now.page : Math.floor(to / PER_PAGE),
      held: now.apps,
    }));
  };

  return (
    <LauncherPlate
      label={t`Launcher`}
      field={
        <LauncherField
          text={text}
          placeholder={t`Search`}
          keys={isTyped ? LIST_KEYS : ALL_KEYS}
          activeID={list[selected] && `${testID}-${list[selected].id}`}
          view="apps"
          testID={`${testID}-field`}
          onChangeText={typed => setState({ ...START, text: typed, front })}
          onKey={onKey}
          onSwitch={onSwitch}
        />
      }
      testID={testID}
    >
      {!isTyped ? (
        <Pages role="none" $noticed={failed !== undefined}>
          {failed ? <Notice role="status" testID={`${testID}-notice`}><Tr>{failed.name} could not be opened.</Tr></Notice> : null}
          <AppGrid
            apps={foundApps.slice(page * PER_PAGE, (page + 1) * PER_PAGE)}
            selected={selected - page * PER_PAGE}
            testID={testID}
            onOpen={open}
          />
          <PageDots
            page={page}
            count={pageCount(foundApps.length)}
            testID={`${testID}-page`}
            onPage={to => setState(s => ({ ...s, page: to, selectedId: undefined }))}
          />
        </Pages>
      ) : list.length > 0 ? (
        <LauncherResults
          apps={foundApps}
          answer={answer}
          isCopied={answer !== undefined && copied === answer}
          commandsApp={shownFront?.app}
          commands={foundCommands}
          selected={selected}
          testID={testID}
          onOpen={open}
          onRun={runCommand}
          onCopy={copy}
        />
      ) : installed ? (
        <NoResults testID={`${testID}-none`} />
      ) : null}
    </LauncherPlate>
  );
};
