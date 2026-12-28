// The window's header (windowHeader.tsx, T545): a window with pages, with Back and Forward, one
// without (New Message), a long title, and an inactive window. Back, Forward, the two buttons that
// change the page and the search field work.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import {
  Back, CommandWindow, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS, useCommandHandler,
  useCommandRegistry,
} from "@rouge-kit/commands";
import { circleQuestionMark, squarePen } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { IconButton } from "./iconButton.tsx";
import { NavigationButtons } from "./navigationButtons.tsx";
import { SearchField } from "./searchField.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { WindowHeader } from "./windowHeader.tsx";

//
// Constants.
//

const KEYMAP = defineShortcuts(STANDARD_COMMANDS, STANDARD_SHORTCUTS, STANDARD_ALTERNATES);

const PAGES = ["Wi‑Fi", "Network", "A much longer page title, about one network's details"];

//
// Props.
//

interface HeaderWindowProps {
  readonly width: number;
  readonly hasPages: boolean;
  readonly isActive?: boolean;
  readonly defaultPage: number;
  readonly testID: string;
}

interface PageStepsProps {
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly onStep: (step: number) => void;
}

//
// Style.
//

const Stack = tiwi(Column)`
  items-start
  gap-8
`;

const Page = tiwi(Column)`
  items-start
  gap-fields
  p-page
`;

//
// Component.
//

const PageSteps: FC<PageStepsProps> = props => {
  const { canGoBack, canGoForward, onStep } = props;

  useCommandHandler(Back, () => onStep(-1), { isEnabled: canGoBack });
  useCommandHandler(Forward, () => onStep(1), { isEnabled: canGoForward });

  return undefined;
};

const HeaderWindow: FC<HeaderWindowProps> = props => {
  const { width, hasPages, isActive, defaultPage, testID } = props;
  const registry = useCommandRegistry(KEYMAP);
  const [history, setHistory] = useState({ pages: [0, defaultPage], at: 1 });
  const [query, setQuery] = useState("");
  const page = history.pages[history.at] ?? 0;

  return (
    <CommandWindow registry={registry}>
      <PageSteps canGoBack={history.at > 0} canGoForward={history.at < history.pages.length - 1} onStep={(step) => setHistory((h) => ({ ...h, at: h.at + step }))} />
      <WindowFrame title="Settings" isActive={isActive} layout="unified" width={width} height={200} testID={testID} header={
        <WindowHeader title={PAGES[page] ?? ""} testID={`${testID}-header`}
          startButtons={hasPages ? <NavigationButtons testID={`${testID}-navigation`} /> : <IconButton icon={squarePen} label="New Message" />}
          search={<SearchField variant="light" value={query} onChange={setQuery} />}>
          <IconButton icon={circleQuestionMark} label="Help" />
        </WindowHeader>
      }>
        <WindowContent isAlone>
          <Page role="none">
            <Button testID={`${testID}-next`} onPress={() => setHistory((h) => ({ pages: [...h.pages.slice(0, h.at + 1), (page + 1) % PAGES.length], at: h.at + 1 }))}>Next Page</Button>
          </Page>
        </WindowContent>
      </WindowFrame>
    </CommandWindow>
  );
};

//
// Entries.
//

export const WindowHeaders = entry("Window header", () => (
  <Stack role="none">
    <HeaderWindow width={800} hasPages defaultPage={1} testID="header-pages" />
    <HeaderWindow width={800} hasPages={false} defaultPage={0} testID="header-plain" />
    <HeaderWindow width={600} hasPages defaultPage={2} testID="header-long" />
    <HeaderWindow width={800} hasPages isActive={false} defaultPage={1} testID="header-inactive" />
  </Stack>
), { group: "Patterns/Window header", size: "content", background: "sunken" });
