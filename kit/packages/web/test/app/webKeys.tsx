// A web view beside a field, in a window with commands (test/web_keys.py): which keys are the window's while the
// page has the keyboard. WEB_QUIT says what the app does about Quit: `counted`, a handler of its own that counts
// the presses and keeps the app open; `disabled`, the same handler switched off; `none`, a table without the
// command; `standard`, no handler. The last two end the app. `browser` has a browser's commands, each noted as it
// runs, with New Tab kept from pages (T2859).
import { useRef, useState, type FC } from "react";
import { Back, CloseWindow, command, CommandWindow, defineShortcuts, Find, Quit, Reload, role, SHARED_SHORTCUTS, STANDARD_COMMANDS, STANDARD_SHORTCUTS, Undo, useCommandHandler, useCommandRegistry, type Command, type MenuBarMenu } from "@rouge-kit/commands";
import { TextInput } from "@rouge-kit/components";
import { quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewHandle, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

const MODE = process.env.WEB_QUIT ?? "counted";
const START: WebViewState = { url: "", title: "", isLoading: true, canGoBack: false, canGoForward: false };
const Other = command("app.other", { title: "Other" });
const NewTab = command("app.newTab", { title: "New Tab" });
const Stop = command("view.stop", { title: "Stop" });
const Jump = command("app.jump", { title: "Jump" });
const BROWSER = [NewTab, CloseWindow, Reload, Stop, Back, Find, Undo, Jump, Quit] as const;
const KEPT = [NewTab] as const;
const KEYMAP =
  MODE === "none" ? defineShortcuts([Other], { "app.other": "Mod+J" })
    : MODE === "browser" ? defineShortcuts(BROWSER, {
        "app.newTab": "Mod+T",
        "window.close": STANDARD_SHORTCUTS["window.close"],
        "view.reload": SHARED_SHORTCUTS["view.reload"],
        "view.stop": "Mod+.",
        "go.back": STANDARD_SHORTCUTS["go.back"],
        "edit.find": SHARED_SHORTCUTS["edit.find"],
        "edit.undo": STANDARD_SHORTCUTS["edit.undo"],
        "app.jump": "J",
        "app.quit": STANDARD_SHORTCUTS["app.quit"],
      })
    : defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS);
const MENUS: readonly MenuBarMenu[] = MODE === "none" ? [] : [{ title: "File", items: [role("quit")] }];

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  flex-col
  p-4
  gap-2
`;

const Place = tiwi.view`
  w-96
  h-80
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Handler: FC<{ readonly onQuit: () => void }> = props => {
  const { onQuit } = props;
  useCommandHandler(Quit, onQuit, { isEnabled: MODE !== "disabled" });
  return undefined;
};

const Noted: FC<{ readonly command: Command<string, void>; readonly onRun: (id: string) => void }> = props => {
  const { command: noted, onRun } = props;
  useCommandHandler(noted, () => onRun(noted.id));
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const [state, setState] = useState(START);
  const [text, setText] = useState("");
  const [quits, setQuits] = useState(0);
  const [ran, setRan] = useState<readonly string[]>([]);
  const page = useRef<WebViewHandle>(null);
  const note = (id: string) => {
    setRan(before => [...before, id]);
    // A real Reload, which is what a person wants of a page that has stopped.
    if (id === Reload.id) {
      page.current?.reload();
    }
  };

  return (
    <CommandWindow registry={registry} keptFromPages={MODE === "browser" ? KEPT : undefined}>
      <Page>
        {MODE === "counted" || MODE === "disabled" ? <Handler onQuit={() => setQuits(n => n + 1)} /> : undefined}
        {MODE === "browser" ? BROWSER.map(each => <Noted key={each.id} command={each} onRun={note} />) : undefined}
        <Place>
          <WebView ref={page} src={process.env.WEB_START ?? "stand-in:keys"} testID="page" onStateChange={setState} />
        </Place>
        <TextInput label="Field" testID="field" value={text} onChange={setText} />
        <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>{`title=${state.title}`}</Readout>
        <Readout testID="out-field" role="status" aria-label={`out-field=${text}`}>{`field=${text}`}</Readout>
        <Readout testID="out-ran" role="status" aria-label={`out-ran=${ran.join(" ")}`}>{`ran=${ran.join(" ")}`}</Readout>
        <Readout testID="out-quits" role="status" aria-label={`out-quits=${quits}`}>{`quits=${quits}`}</Readout>
      </Page>
    </CommandWindow>
  );
};

render(
  <Window title="Web keys" initialSize={{ width: 440, height: 560 }} onClose={quit}>
    <App />
  </Window>,
);
