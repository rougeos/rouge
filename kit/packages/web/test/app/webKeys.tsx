// A web view beside a field, in a window with commands (test/web_keys.py): which keys are the window's while the
// page has the keyboard. WEB_QUIT says what the app does about Quit: `counted`, a handler of its own that counts
// the presses and keeps the app open; `disabled`, the same handler switched off; `none`, a table without the
// command; `standard`, no handler. The last two end the app.
import { useState, type FC } from "react";
import { command, CommandWindow, defineShortcuts, Quit, role, STANDARD_COMMANDS, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry, type MenuBarMenu } from "@rouge-kit/commands";
import { TextInput } from "@rouge-kit/components";
import { quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

const MODE = process.env.WEB_QUIT ?? "counted";
const START: WebViewState = { url: "", title: "", isLoading: true, canGoBack: false, canGoForward: false };
const Other = command("app.other", { title: "Other" });
const KEYMAP =
  MODE === "none" ? defineShortcuts([Other], { "app.other": "Mod+J" }) : defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS);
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

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const [state, setState] = useState(START);
  const [text, setText] = useState("");
  const [quits, setQuits] = useState(0);

  return (
    <CommandWindow registry={registry}>
      <Page>
        {MODE === "counted" || MODE === "disabled" ? <Handler onQuit={() => setQuits(n => n + 1)} /> : undefined}
        <Place>
          <WebView src={process.env.WEB_START ?? "stand-in:keys"} testID="page" onStateChange={setState} />
        </Place>
        <TextInput label="Field" testID="field" value={text} onChange={setText} />
        <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>{`title=${state.title}`}</Readout>
        <Readout testID="out-field" role="status" aria-label={`out-field=${text}`}>{`field=${text}`}</Readout>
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
