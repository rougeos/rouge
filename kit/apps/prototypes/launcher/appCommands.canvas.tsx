// Two ways to an app's commands without its menus, put to the owner (T741): the launcher finds them
// beside the apps, and a panel of its own lists every shortcut. The panels are the launcher's own
// (kit/apps/shell-launcher), over the desktop prototype. The commands are those of the Files window
// behind, so a command that is picked runs there, and the menu bar shows where it is.
//
// The way from a real app to the launcher is not built: here the list is read from the window's
// registry as the panel opens, once, as it is designed (kit/docs/proposals/app-commands-on-the-desktop.md).
import { useEffect, useMemo, useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import {
  CloseWindow, currentPlatform, matches, Minimize, parseStroke, Paste, useCommandRegistry, Zoom,
  type Command, type CommandRegistry, type ResolvedMenuItem,
} from "@rouge-kit/commands";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { addKeyListener, fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { LauncherPanel } from "../../shell-launcher/src/launcherPanel.tsx";
import { ShortcutsPanel } from "../../shell-launcher/src/shortcutsPanel.tsx";
import { useAppCommands, type AppCommand, type AppCommandsController } from "../../shell-launcher/src/useAppCommands.ts";
import { useLauncherApps, type LauncherApp } from "../../shell-launcher/src/useLauncherApps.ts";
import { Desktop } from "../desktop/desktop.tsx";
import {
  AsColumns, AsGallery, AsIcons, BringAllToFront, FILES_KEYMAP, FILES_MENUS, FilesHelp, NewWindow, ShowPathBar, ShowStatusBar,
} from "../files/commands.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Shown = "shortcuts" | "launcher" | "closed";
type Disabled = "leftOut" | "dimmed";

//
// Constants.
//

const SHOWN: { value: Shown; label: string }[] = [
  { value: "shortcuts", label: "The shortcuts" },
  { value: "launcher", label: "The launcher" },
  { value: "closed", label: "Neither" },
];
const DISABLED: { value: Disabled; label: string }[] = [{ value: "leftOut", label: "Left out" }, { value: "dimmed", label: "Dimmed, last" }];

const NOTES = [
  "The shortcuts: Command-? opens and closes the list, in this window too. All of Files' shortcuts are there under the titles of its menus, then the desktop's own. Type to find one, Up and Down to go to it, Return to run it. A command that cannot run now is dimmed.",
  "The launcher: on the Mac Command-Space is the Mac's own, so the switch above opens it here. Type “do” or “new”: the apps come first, then at most four commands of Files, with their place in its menus.",
  "What is picked runs in the Files window behind. Try Documents, New Folder, or Downloads. Press a file first, and Open and Select All can run too.",
  "What is fake: the apps, the disk, and what New Window, Close, Paste, the other views, Minimize, Zoom, the two bars and Files Help do. They only show here that they ran.",
];

const app = (name: string): LauncherApp => ({ id: `org.example.${name.replace(/\W/g, "")}`, name, icon: undefined });
const FILES_APP = app("Files");
const APPS = [
  FILES_APP,
  ...[
    "Settings", "Task Manager", "Tasks", "Web", "Address Book", "Audio Mixer", "Calculator", "Calendar", "Camera", "Clock", "Document Viewer",
    "Drawing Board", "Image Viewer", "Mail", "Maps", "Music", "News", "Notes", "Photo Library", "Podcasts", "Screenshot", "Terminal", "Video Player", "Weather",
  ].map(app),
];

const DESKTOP_COMMANDS: readonly AppCommand[] = [["Launcher", "Mod+Space"], ["Shortcuts", "Mod+?"], ["Emoji & Symbols", "Mod+Ctrl+Space"]]
  .map(([name, shortcut]) => ({ id: `desktop.${name}`, name: name!, place: [], shortcut, isChecked: undefined, isDisabled: false }));

const SHORTCUTS_KEY = parseStroke("Mod+?");

//
// Functions.
//

/** What Files says of its commands: a row for each item of its menus. */
function rowsOf(items: readonly ResolvedMenuItem[], place: readonly string[]): AppCommand[] {
  return items.flatMap(item => {
    if (item.kind === "submenu") {
      return rowsOf(item.items, [...place, String(item.title)]);
    }
    if (item.kind === "separator") {
      return [];
    }
    return [{ id: item.value, name: String(item.title), place, shortcut: item.shortcut, isChecked: item.isChecked, isDisabled: !item.isEnabled }];
  });
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Main = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

// A press outside the panel puts it away, as the compositor does, and does nothing else.
const Outside = tiwi.view`
  absolute
  inset-0
`;

const Middle = tiwi.view`
  absolute
  start-[368px]
  top-[110px]
`;

const Notes = tiwi(Column)`
  w-[392px]
  gap-3
`;

const Ran = tiwi.text`
  text-sm
  text-primary
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

//
// Component.
//

/** Stands in for what the Files prototype does not do, so that its commands are not all dimmed. */
function useStandIns(registry: CommandRegistry) {
  const [bars, setBars] = useState({ path: false, status: true });
  useEffect(() => {
    const on = (command: Command, run: () => void, isChecked?: boolean) => registry.register(registry.root, command, run, { isEnabled: true, isChecked });
    const all = [
      ...[NewWindow, CloseWindow, Paste, Minimize, Zoom, BringAllToFront, FilesHelp].map(command => on(command, () => {})),
      ...[AsIcons, AsColumns, AsGallery].map(command => on(command, () => {}, false)),
      on(ShowPathBar, () => setBars(b => ({ ...b, path: !b.path })), bars.path),
      on(ShowStatusBar, () => setBars(b => ({ ...b, status: !b.status })), bars.status),
    ];
    return () => all.forEach(one => one.remove());
  }, [registry, bars]);
}

const AppCommands: FC = () => {
  const k = useKnobs({
    shown: knob<Shown>("shortcuts", SHOWN.map(s => s.value)),
    cannotRun: knob<Disabled>("leftOut", DISABLED.map(d => d.value)),
  });
  const registry = useCommandRegistry(FILES_KEYMAP, FILES_MENUS);
  const [ran, setRan] = useState<string | undefined>(undefined);
  const [closings, setClosings] = useState(0);
  useStandIns(registry);

  const close = () => {
    setKnobs({ shown: "closed" });
    setClosings(n => n + 1);
  };

  useEffect(() => addKeyListener(e => {
    if (matches(SHORTCUTS_KEY, e, currentPlatform())) {
      setKnobs({ shown: k.shown === "shortcuts" ? "closed" : "shortcuts" });
    }
  }), [k.shown]);

  // Asked as the panel opens, and not again until the next opening. The window's handlers are there one
  // commit after the first drawing.
  const [answer, setAnswer] = useState<readonly AppCommand[]>([]);
  useEffect(() => {
    if (k.shown !== "closed") {
      setAnswer(registry.snapshot().menus.flatMap(menu => rowsOf(menu.items, [menu.title])));
    }
  }, [registry, k.shown]);

  const fakes = useMemo(() => {
    const commands: AppCommandsController = {
      app: FILES_APP,
      commands: answer,
      desktopCommands: DESKTOP_COMMANDS,
      run: command => {
        if (command.id === "desktop.Launcher") {
          setKnobs({ shown: "launcher" });
        } else if (command.id === "desktop.Shortcuts") {
          setKnobs({ shown: "shortcuts" });
        } else {
          FILES_MENUS.some(menu => registry.invokeMenuItem(menu.items, command.id));
        }
        setRan([...command.place, command.name].join(" › "));
      },
    };
    return [
      fake(useAppCommands, () => commands),
      fake(useLauncherApps, () => ({ apps: APPS, failed: undefined, start: started => setRan(`${started.name} was opened`) })),
    ];
  }, [registry, answer]);

  return (
    <Layout>
      <Main>
        <Controls>
          <ControlLabel>Open</ControlLabel>
          <SegmentedControl label="Open" options={SHOWN} value={k.shown} size="small" testID="commands-shown" onChange={shown => setKnobs({ shown })} />
          <ControlLabel>A command that cannot run, in the launcher</ControlLabel>
          <SegmentedControl label="Cannot run" options={DISABLED} value={k.cannotRun} size="small" testID="commands-disabled" onChange={cannotRun => setKnobs({ cannotRun })} />
        </Controls>
        <Screen role="none">
          <Desktop initialFocus="files" showsFocusedOnly filesCommands={registry} testID="commands-desktop" />
          {k.shown === "closed" ? null : (
            <>
              <Outside role="none" focusable={false} testID="commands-outside" onPress={close} />
              <Middle role="none">
                <Fakes fakes={fakes}>
                  {k.shown === "launcher" ? (
                    <LauncherPanel closings={closings} shouldShowDisabled={k.cannotRun === "dimmed"} testID="launcher" onClose={close} />
                  ) : (
                    <ShortcutsPanel closings={closings} testID="shortcuts" onClose={close} />
                  )}
                </Fakes>
              </Middle>
            </>
          )}
        </Screen>
      </Main>
      <Notes>
        <Ran testID="commands-ran">{ran === undefined ? "Nothing was run yet" : `Last: ${ran}`}</Ran>
        {NOTES.map(note => <Note key={note}>{note}</Note>)}
      </Notes>
    </Layout>
  );
};

export const AppCommandsEntry = entry("Launcher: an app's commands", () => <AppCommands />, {
  group: "Desktop/Launcher", size: [1904, 984], padding: 24, background: "sunken", db: `${FILES}\n${MESSAGES}`, now: NOW,
});
