// A window with a header (test/window_header.py, T545): pages with long and short titles, Back and
// Forward (the standard commands), a button at the end and the search field. HEADER=drawn draws
// the frame, with its own window controls; otherwise it is the app's own window, whose controls the
// compositor draws. Its state goes to its log at each change.
import { useEffect, useState, type FC } from "react";
import {
  Back, CommandWindow, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry,
} from "@rouge-kit/commands";
import { ellipsis } from "@rouge-kit/icons";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, IconButton, NavigationButtons, SearchField, WindowContent, WindowFrame, WindowHeader } from "../../src/index.ts";

//
// Constants.
//

const KEYMAP = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);
const TITLES = ["Wi-Fi", "A much longer page title", "Network"];
const IS_DRAWN = process.env.HEADER === "drawn";
const [WIDTH, HEIGHT] = [Number(process.env.HEADER_WIDTH ?? 800), 360];

//
// Props.
//

interface PlacesProps {
  readonly place: number;
  readonly onGo: (place: number) => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  items-start
  p-page
`;

//
// Component.
//

const Places: FC<PlacesProps> = props => {
  const { place, onGo } = props;

  useCommandHandler(Back, () => onGo(place - 1), { isEnabled: place > 0 });
  useCommandHandler(Forward, () => onGo(place + 1), { isEnabled: place < TITLES.length - 1 });

  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [place, setPlace] = useState(0);
  const [query, setQuery] = useState("");
  const [more, setMore] = useState(0);
  const [lights, setLights] = useState<string[]>([]);
  const press = (name: string) => () => setLights((l) => [...l, name]);

  useEffect(() => {
    console.error(JSON.stringify({ event: "state", place, query, more, lights }));
  }, [place, query, more, lights]);

  return (
    <CommandWindow registry={registry}>
      <Places place={place} onGo={setPlace} />
      <WindowFrame title="Header" isAppWindow={!IS_DRAWN} layout="unified" width={WIDTH} height={HEIGHT} testID="win"
        onClose={press("close")} onMinimize={press("minimize")} onZoom={press("zoom")} header={
          <WindowHeader title={TITLES[place] ?? ""} testID="head" startButtons={<NavigationButtons testID="nav" />}
            search={<SearchField variant="light" value={query} onChange={setQuery} testID="search" />}>
            <IconButton icon={ellipsis} label="More" testID="more" onPress={() => setMore((n) => n + 1)} />
          </WindowHeader>
        }>
        <WindowContent isAlone>
          <Page role="none" testID="page">
            <Button testID="next" onPress={() => setPlace((p) => (p + 1) % TITLES.length)}>Next Page</Button>
          </Page>
        </WindowContent>
      </WindowFrame>
    </CommandWindow>
  );
};

render(<App />);
