// The header navigation's options on the canvas (T545): a Settings-like window whose header can
// be any of four patterns, with one switch to flip between them on the same pages, and the four
// side by side on a deep page with a long title, scrolled under the header. Each entry gets a
// new database from the fixture when it is opened; the place each window shows is a row in it.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl, type SegmentOption } from "@rouge-kit/components";
import { NavigationWindow, type HeaderPattern } from "./navigationWindow.tsx";
import type { HeaderPlacement } from "./pageHeaderBar.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Header navigation";

const FIXTURE = "CREATE TABLE page_places (window TEXT PRIMARY KEY, stack TEXT NOT NULL, at INTEGER NOT NULL);";

const PATTERNS: SegmentOption<HeaderPattern>[] = [
  { value: "back", label: "A. Back and Title" },
  { value: "history", label: "B. Back and Forward" },
  { value: "path", label: "C. Path" },
  { value: "parent", label: "D. Back Names the Parent" },
];

const PLACEMENTS: SegmentOption<HeaderPlacement>[] = [
  { value: "card", label: "At the Card's Edge" },
  { value: "column", label: "On the Content Column" },
];

const CAPTIONS: Readonly<Record<HeaderPattern, string>> = {
  back: "A. Back alone, then the page's title. Back goes to the parent page; disabled on an area's page.",
  history: "B. Back and Forward joined, as in Files. They walk the places shown, an area chosen in the sidebar included.",
  path: "C. The path of crumbs: each crumb before the last goes back to its page; no Back button.",
  parent: "D. Back names the page it goes to, and the title is centered (of the study's: a lost person reads where Back leads). A long title slides off center before it is cut. Back's name changes at once: a Button's label cannot hold a CrossFade (T532).",
};

const PLACEMENT_NOTE = "The second switch sets where the header starts: at the card's edge (as T372), or on the content column, the edge of the panels below.";

const NOTE = "Try: Network, Wi‑Fi, a network, DNS Servers (four levels); Apps, an app, Notifications; Command-[ and Command-] (or the Go menu); a search for \"dns\" opens a page four levels in. The title cross-fades on a change (CrossFade); the content does not move in, it is the new page at once, from its top. The header is the Messages header: the card's color at rest, what scrolls under it blurred. What is fake: every page and value is made up; switches keep their own state and apply nothing; the place is kept in this entry's database (a new one each time the entry opens), as an app keeps it so that its window reopens on the same page. Not built, because the framework has no event for them yet: the mouse's back button and a touchpad swipe.";

//
// Style.
//

const Switches = tiwi.view`
  flex
  flex-row
  gap-4
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-10
  w-[1488px]
`;

const Labelled = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Caption = tiwi.text`
  w-[720px]
  text-xs
  font-semibold
  text-primary
  whitespace-normal
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal

  ${{
    width: {
      window: "w-[980px]",
      grid: "w-[1488px]",
    },
  }}
`;

//
// Entries.
//

const Compare: FC = () => {
  const [pattern, setPattern] = useState<HeaderPattern>("back");
  const [placement, setPlacement] = useState<HeaderPlacement>("card");

  return (
    <Page>
      <Switches>
        <SegmentedControl label="Pattern" options={PATTERNS} value={pattern} testID="hn-pattern" onChange={setPattern} />
        <SegmentedControl label="Where the header starts" options={PLACEMENTS} value={placement} testID="hn-placement" onChange={setPlacement} />
      </Switches>
      <NavigationWindow pattern={pattern} placement={placement} windowId="compare" start={["network", "wifi", "net-home"]} width={980} height={680} testID="hn" />
      <Note $width="window">{`${CAPTIONS[pattern]} ${PLACEMENT_NOTE} ${NOTE}`}</Note>
    </Page>
  );
};

export const HeaderNavigationCompare = entry("Header navigation (compare)", () => <Compare />,
  { group: GROUP, size: [1028, 880], db: FIXTURE, keywords: ["back", "breadcrumbs", "settings"] });

export const HeaderNavigationDeep = entry("Header navigation: a long title, scrolled (compare)", () => (
  <Page>
    <Grid>
      {PATTERNS.map(({ value: pattern, label }) => (
        <Labelled key={pattern}>
          <Caption>{label}</Caption>
          <NavigationWindow pattern={pattern} placement="card" windowId={`deep-${pattern}`} start={["network", "wifi", "net-long"]} width={720} height={460} isInitiallyAtEnd testID={`hn-${pattern}`} />
        </Labelled>
      ))}
    </Grid>
    <Note $width="grid">{`Each window opens on a network three levels in, with a name too long for one line, scrolled to its end so the rows pass under the header. ${Object.values(CAPTIONS).join(" ")} ${NOTE}`}</Note>
  </Page>
), { group: GROUP, size: [1536, 1240], db: FIXTURE, keywords: ["back", "breadcrumbs", "settings"] });
