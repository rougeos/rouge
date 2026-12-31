// Web views over the stand-in engine (test/web_view.py): one that is always there, one that is opened
// and closed beside it, a field and a count of the app's own, and what the first view told the app.
import { Component, useState, type FC, type ReactNode } from "react";
import { CommandWindow, defineShortcuts, role, STANDARD_COMMANDS, STANDARD_SHORTCUTS, useCommandRegistry, type MenuBarMenu } from "@rouge-kit/commands";
import { Button, Column, CommandMenuBar, Row, TextInput } from "@rouge-kit/components";
import { quit, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { privateProfile, profile, WebView, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

// `default` leaves the view's own.
const PROFILE = process.env.WEB_PROFILE;

const START: WebViewState = { url: "", title: "", isLoading: true, canGoBack: false, canGoForward: false };
const KEYMAP = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS);
const MENUS: readonly MenuBarMenu[] = [{ title: "Edit", items: [role("cut"), role("copy"), role("paste"), role("selectAll")] }];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

interface RefusedProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  p-4
  gap-2
  bg-surface-1
`;

const Line = tiwi(Row)`
  gap-2
`;

const Place = tiwi.view`
  w-80
  h-48
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

/** An Edit menu in the window, for the check of the clipboard. */
const Menu: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  return (
    <CommandWindow registry={registry}>
      <CommandMenuBar registry={registry} testID="bar" title={menu => <Button>{menu.title}</Button>} />
    </CommandWindow>
  );
};

// What a view threw, in its place.
class Refused extends Component<RefusedProps, { readonly said?: string }> {
  static getDerivedStateFromError = (error: Error) => ({ said: error.message });
  override state: { readonly said?: string } = {};
  override render() {
    return this.state.said === undefined ? this.props.children : <Out id="refused" value={this.state.said} />;
  }
}

const App: FC = () => {
  const [src, setSrc] = useState(process.env.WEB_START ?? "stand-in:");
  const [state, setState] = useState(START);
  const [store, setStore] = useState(() => (PROFILE === undefined ? undefined : PROFILE === "private" ? privateProfile() : profile(PROFILE)));
  const [other, setOther] = useState(START);
  const [hasOther, setHasOther] = useState(false);
  const [count, setCount] = useState(0);
  const [text, setText] = useState("");

  return (
    <Page>
      {process.env.WEB_MENU ? <Menu /> : undefined}
      <Line>
        <Button testID="count" onPress={() => setCount((n) => n + 1)}>Count</Button>
        <Button testID="other" onPress={() => setHasOther((has) => !has)}>Other</Button>
        <Button testID="flood" onPress={() => setSrc("stand-in:flips")}>Flood</Button>
        <Button testID="unasked" onPress={() => setSrc("stand-in:copies-unasked")}>Unasked</Button>
        <Button testID="variable" onPress={() => { process.env.KIT_WEB_DATA = "/nothing/here"; }}>Variable</Button>
        <Button testID="move" onPress={() => setStore(profile("moved"))}>Move</Button>
        <Button testID="quit" onPress={() => quit()}>Quit</Button>
      </Line>
      <TextInput testID="field" label="Field" value={text} onChange={setText} />
      <Line>
        <Place>
          <Refused>
            <WebView src={src} profile={store} testID="page" onStateChange={setState} />
          </Refused>
        </Place>
        {hasOther ? (
          <Place>
            <WebView src="stand-in:" testID="second" onStateChange={setOther} />
          </Place>
        ) : undefined}
      </Line>
      <Button testID="after">After</Button>
      <Out id="address" value={state.url} />
      <Out id="title" value={state.title} />
      <Out id="loading" value={state.isLoading ? "yes" : "no"} />
      <Out id="other" value={other.title} />
      <Out id="count" value={String(count)} />
      <Out id="field" value={text || "empty"} />
    </Page>
  );
};

render(<App />);
