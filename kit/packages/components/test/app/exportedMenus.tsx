// Windows whose menus the desktop reads (test/exported_menus.py, T741). MENUS_START has the windows of
// the start, and a socket at MENUS_SOCK takes one JSON line with those to render from then on (or `null`:
// the same), and answers with the commands that have run, in order:
//
//   [{"key":"a","isBold":false,"canErase":true}]     {"ran":["a bold"]}
//
// One with `hasMenus: false` has none, and one with `hasCommands: false` says nothing of commands at all. Of two with
// the same `id` the later is shown in the first one's window.
import { rmSync } from "node:fs";
import { createServer } from "node:net";
import { useEffect, useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, item, separator, submenu, useCommandHandler, useCommandRegistry, type MenuBarMenu } from "@rouge-kit/commands";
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
}

const SOCK = process.env.MENUS_SOCK ?? "";
const START: readonly Said[] = JSON.parse(process.env.MENUS_START ?? "[]");
const MIN = { width: 200, height: 150 };
const SIZE = { width: 420, height: 300 };

const Bold = command("text.bold", { title: "Bold" });
const Erase = command("text.eraseAll", { title: "Erase_All" });
const One = command("recent.one", { title: "One" });
const KEYMAP = defineShortcuts([Bold, Erase, One], { "text.bold": "Mod+B", "text.eraseAll": "Mod+Shift+Backspace", "recent.one": "none" });
const MENUS: MenuBarMenu[] = [
  { title: "Text", items: [item(Bold), separator, submenu("Recent", [item(One)])] },
  { title: "Edit", items: [item(Erase)] },
];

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

//
// Component.
//

const Handlers: FC<{ readonly said: Said }> = props => {
  const { key, isBold = false, canErase = true } = props.said;
  useCommandHandler(Bold, () => { ran.push(`${key} bold`); }, { isChecked: isBold });
  useCommandHandler(Erase, () => { ran.push(`${key} erase`); }, { isEnabled: canErase });
  useCommandHandler(One, () => { ran.push(`${key} one`); });
  return null;
};

const Shown: FC<{ readonly said: Said }> = props => {
  const { said } = props;
  return (
    <WindowFrame title={`Window ${said.key}`} isAppWindow>
      <Page testID={`page-${said.key}`} />
    </WindowFrame>
  );
};

const Content: FC<{ readonly said: Said }> = props => {
  const { said } = props;
  const registry = useCommandRegistry(KEYMAP, said.hasMenus === false ? [] : MENUS);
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
  return windows.map((said) => (
    <Window key={said.key} id={said.id ?? said.key} title={`Window ${said.key}`} minSize={MIN} initialSize={SIZE}
      onClose={() => setWindows((now) => now.filter((other) => other.key !== said.key))}>
      {said.hasCommands === false ? <Shown said={said} /> : <Content said={said} />}
    </Window>
  ));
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
