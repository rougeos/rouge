// A small browser built from plain framework elements: an address field, back, forward and
// reload, and the page below in a rounded, clipped panel. One of our popovers opens over the
// page, a second web view sits beside it, and a button animates the side view's size and
// opacity on a spring: web content is an element of our scene like any other.
import { WebView, type WebViewHandle, type WebViewState } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useRef, useState, type FC } from "react";
import { Tool } from "./tool.tsx";

//
// Constants.
//

/** What was typed in the address field as an address: as it is with a scheme, https for a host
 *  name, a search otherwise. */
function normalise(s: string) {
  const t = s.trim();
  if (/^[a-z]+:/i.test(t)) return t;
  if (t.includes(".") && !t.includes(" ")) return `https://${t}`;
  return `https://duckduckgo.com/?q=${encodeURIComponent(t)}`;
}

//
// Props.
//

export interface AppProps {
  /** The main page's first address. */
  readonly start: string;
  /** The side page's address. */
  readonly side: string;
}

//
// Style.
//

const Screen = tiwi.view`
  flex-row
  w-full
  h-full
  gap-3
  p-3
  bg-canvas
`;

const Main = tiwi.view`
  grow
  h-full
  gap-2
`;

const Bar = tiwi.view`
  flex-row
  items-center
  gap-1
  h-9
`;

const Address = tiwi.input`
  grow
  h-8
  px-3
  rounded-lg
  bg-surface
  text-sm
  text-ink
  border
  border-line
  focus:border-accent
`;

const Status = tiwi.view`
  flex-row
  items-center
  gap-2
  h-4
  px-1
`;

const PageTitle = tiwi.text`
  text-xs
  text-muted
  truncate
  grow
`;

const Timing = tiwi.text`
  text-xs
  text-muted
`;

const Panel = tiwi.view`
  grow
  w-full
  rounded-2xl
  corner-continuous
  overflow-hidden
  border
  border-line
  bg-surface
`;

const Page = tiwi(WebView)`
  w-full
  h-full
`;

const Popover = tiwi.view`
  absolute
  right-14
  top-12
  w-64
  gap-2
  p-4
  rounded-xl
  corner-continuous
  bg-surface/90
  backdrop-blur-lg
  border
  border-line
  shadow-xl
  enter-standard
  exit-standard
`;

const PopoverTitle = tiwi.text`
  text-sm
  font-semibold
  text-ink
`;

const PopoverText = tiwi.text`
  text-xs
  text-muted
`;

const Side = tiwi.view`
  h-full
  rounded-2xl
  corner-continuous
  overflow-hidden
  border
  border-line
  bg-surface
`;

//
// Component.
//

export const App: FC<AppProps> = props => {
  const { start, side } = props;
  const page = useRef<WebViewHandle>(null);
  const [state, setState] = useState<WebViewState>({ url: start, title: "", isLoading: true, canGoBack: false, canGoForward: false });
  const [address, setAddress] = useState(start);
  const [isEditing, setIsEditing] = useState(false);
  const [isPopoverShown, setIsPopoverShown] = useState(false);
  const [isSmall, setIsSmall] = useState(false);
  const [first, setFirst] = useState<number | undefined>(undefined);

  return (
    <Screen>
      <Main>
        <Bar>
          <Tool testID="back" label="‹" isDisabled={!state.canGoBack} onPress={() => page.current?.back()} />
          <Tool testID="forward" label="›" isDisabled={!state.canGoForward} onPress={() => page.current?.forward()} />
          <Tool testID="reload" label={state.isLoading ? "×" : "↻"} onPress={() => (state.isLoading ? page.current?.stop() : page.current?.reload())} />
          <Address
            testID="address"
            value={isEditing ? address : state.url}
            onFocus={() => (setIsEditing(true), setAddress(state.url))}
            onBlur={() => setIsEditing(false)}
            onChangeText={setAddress}
            onSubmit={(t) => (page.current?.navigate(normalise(t)), setIsEditing(false))}
          />
          <Tool testID="popover" label="☰" onPress={() => setIsPopoverShown((p) => !p)} />
          <Tool testID="animate" label="⇔" onPress={() => setIsSmall((s) => !s)} />
        </Bar>
        <Status>
          <PageTitle>{state.title || " "}</PageTitle>
          <Timing>{first === undefined ? "" : `first frame ${first.toFixed(0)} ms`}</Timing>
        </Status>
        <Panel testID="panel">
          <Page ref={page} testID="page" src={start} onStateChange={setState} onFirstFrame={setFirst} />
        </Panel>
        {isPopoverShown ? (
          <Popover testID="our-popover">
            <PopoverTitle>Our popover</PopoverTitle>
            <PopoverText>Drawn by the framework above the web page, blurred through.</PopoverText>
            <Tool testID="close-popover" label="Close" onPress={() => setIsPopoverShown(false)} />
          </Popover>
        ) : undefined}
      </Main>
      <Side
        testID="side"
        spring={[0.6, 0.25]}
        style={{ w: isSmall ? 220 : 420, opacity: isSmall ? 0.45 : 1, scale: isSmall ? 0.94 : 1 }}
      >
        <Page testID="side-page" src={side} />
      </Side>
    </Screen>
  );
};
