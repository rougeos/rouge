// Windows whose menus the desktop reads (test/exported_menus.py, T741). MENUS_START has the windows of
// the start, and a socket at MENUS_SOCK takes one JSON line with those to render from then on (or `null`:
// the same), and answers with the commands that have run, in order:
//
//   [{"key":"a","isBold":false,"canErase":true}]     {"ran":["a bold"]}
//
// One with `hasMenus: false` has none, and one with `hasCommands: false` says nothing of commands at all. Of two with
// the same `id` the later is shown in the first one's window. One with `isShown: false` is closed for now, and one with
// `isLoose` is in no `<Window>`. `quitMenu`: a menu before the others that holds Quit, `alone` or with an item `more`.
// `count`: a menu with that many items more. `hasField`: a field with the focus, which
// says "word", and a menu with what is done in it; what it says after a change is among what has run.
import { rmSync } from "node:fs";
import { createServer } from "node:net";
import { Fragment, useEffect, useState, type FC } from "react";
import {
  command, CommandWindow, defineShortcuts, item, role, separator, STANDARD_COMMANDS, STANDARD_SHORTCUTS, submenu, useCommandHandler, useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import { WindowFrame } from "@rouge-kit/components";
import { instantly, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

interface Said {
  readonly key: string;
  readonly id?: string;
  readonly isBold?: boolean;
  readonly canErase?: boolean;
  readonly hasMenus?: boolean;
  readonly hasCommands?: boolean;
  readonly isShown?: boolean;
  readonly isLoose?: boolean;
  readonly count?: number;
  readonly hasField?: boolean;
  readonly quitMenu?: "alone" | "more";
}

const SOCK = process.env.MENUS_SOCK ?? "";
const START: readonly Said[] = JSON.parse(process.env.MENUS_START ?? "[]");
const MIN = { width: 200, height: 150 };
const SIZE = { width: 420, height: 300 };

const Bold = command("text.bold", { title: "Bold" });
const Erase = command("text.eraseAll", { title: "Erase_All" });
const One = command("recent.one", { title: "One" });
const KEYMAP = defineShortcuts([...STANDARD_COMMANDS, Bold, Erase, One], { ...STANDARD_SHORTCUTS, "text.bold": "Mod+B", "text.eraseAll": "Mod+Shift+Backspace", "recent.one": "none" });
const MENUS: MenuBarMenu[] = [
  { title: "Text", items: [item(Bold), separator, submenu("Recent", [item(One)])] },
  { title: "Edit", items: [item(Erase)] },
];
const QUIT_MENUS: Record<NonNullable<Said["quitMenu"]>, MenuBarMenu> = {
  alone: { title: "Writer", items: [role("quit")] },
  more: { title: "Writer", items: [item(One), separator, role("quit")] },
};
const FIELD_MENU: MenuBarMenu = { title: "Field", items: [role("cut"), role("copy"), role("paste"), role("selectAll")] };

const ran: string[] = [];
const fromSocket: { set: (windows: readonly Said[]) => void } = { set: () => {} };

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-surface-1
`;

const Field = tiwi.input`
  h-8
  text-sm
`;

//
// Component.
//

const Handlers: FC<{ readonly said: Said }> = props => {
  const { said } = props;
  const { key, isBold = false, canErase = true } = said;
  useCommandHandler(Bold, () => { ran.push(`${key} bold`); }, { isChecked: isBold });
  useCommandHandler(Erase, () => { ran.push(`${key} erase`); }, { isEnabled: canErase });
  useCommandHandler(One, () => { ran.push(`${key} one`); });
  return null;
};

const Shown: FC<{ readonly said: Said }> = props => {
  const { said } = props;
  const [text, setText] = useState("word");
  const type = (next: string) => {
    ran.push(`${said.key} says ${next}`);
    setText(next);
  };
  return (
    <WindowFrame title={`Window ${said.key}`} isAppWindow>
      <Page testID={`page-${said.key}`}>
        {said.hasField ? <Field value={text} onChangeText={type} autoFocus testID={`field-${said.key}`} /> : null}
      </Page>
    </WindowFrame>
  );
};

const Content: FC<{ readonly said: Said }> = props => {
  const { said } = props;
  const { hasMenus = true, count = 0, hasField = false, quitMenu } = said;
  const many = { title: "Many", items: Array.from({ length: count }, () => item(Erase)) };
  const registry = useCommandRegistry(KEYMAP, [...(quitMenu ? [QUIT_MENUS[quitMenu]] : []), ...(hasMenus ? MENUS : []), ...(count ? [many] : []), ...(hasField ? [FIELD_MENU] : [])]);
  return (
    <CommandWindow registry={registry}>
      <Handlers said={said} />
      <Shown said={said} />
    </CommandWindow>
  );
};

const App: FC = () => {
  const [windows, setWindows] = useState(START);
  useEffect(() => {
    fromSocket.set = setWindows;
  }, []);
  return windows.map((said) => {
    const content = said.hasCommands === false ? <Shown said={said} /> : <Content key={said.quitMenu} said={said} />;
    return said.isLoose ? <Fragment key={said.key}>{content}</Fragment> : (
      <Window key={said.key} id={said.id ?? said.key} title={`Window ${said.key}`} minSize={MIN} initialSize={SIZE} isShown={said.isShown}
        onClose={() => setWindows((now) => now.filter((other) => other.key !== said.key))}>
        {content}
      </Window>
    );
  });
};

rmSync(SOCK, { force: true });
createServer((c) => {
  let line = "";
  c.on("data", (d) => {
    line += d;
    if (!line.endsWith("\n")) return;
    const windows = JSON.parse(line) as Said[] | null;
    if (windows) {
      instantly(() => fromSocket.set(windows));
    }
    c.end(`${JSON.stringify({ ran })}\n`);
  });
}).listen(SOCK);

render(<App />);
