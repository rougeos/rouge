// The header navigation on the canvas (T545). The first entry is a Settings-like window to use,
// with a panel of controls at its left that changes the header's look as it is used
// (headerControls.tsx); it opens on a page three levels in, long enough to scroll under the header.
// The second has the looks to start from side by side, and the third the four ways to treat what
// scrolls under the header, in the proposed look; both are scrolled. Each entry gets a new database
// from the fixture when it is opened; the place each window shows is a row in it.
//
// Knobs (for agents; the panel sets the same ones): pattern, and look (null: the entry's own).
// They live outside the entry, so a reload of this code keeps what the panel was set to.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { HeaderControls } from "./headerControls.tsx";
import { LOOKS, type HeaderLook, type HeaderMaterial } from "./headerLook.ts";
import { NavigationWindow, PATTERNS, type HeaderPattern } from "./navigationWindow.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Header navigation";

const FIXTURE = "CREATE TABLE page_places (window TEXT PRIMARY KEY, stack TEXT NOT NULL, at INTEGER NOT NULL);";

/** What the first entry opens with: the look proposed. */
const PROPOSED = LOOKS[1]!.look;

const MATERIALS: readonly { readonly value: HeaderMaterial; readonly label: string }[] = [
  { value: "blur", label: "Blur: 16 pt under 70% of the card's color, to the header's edge" },
  { value: "soft", label: "Soft: the same, weakening to nothing just under the header" },
  { value: "fade", label: "Fade: no bar; the page itself runs out" },
  { value: "solid", label: "Solid: the card's color" },
];

const NOTE = "Scroll the page to see what passes under the header. Try: Back, then another network with a long name; DNS Servers, one level further in; Command-[ and Command-]. What is fake: every page and value is made up, and switches apply nothing.";

//
// Style.
//

const Stage = tiwi(Row)`
  gap-6
`;

const WindowColumn = tiwi(Column)`
  gap-4
`;

const Grid = tiwi(Row)`
  flex-wrap
  gap-10
  w-[1488px]
`;

const Labelled = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  w-[720px]
  text-xs
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  w-[940px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Entries.
//

const Compare: FC = () => {
  const { pattern, look } = useKnobs({
    pattern: knob<HeaderPattern>("back", PATTERNS.map((p) => p.value)),
    look: knob<HeaderLook | null>(null),
  });
  const shown = look ?? PROPOSED;

  return (
    <Stage role="none">
      <HeaderControls look={shown} pattern={pattern} testID="hn-controls" onLook={(l) => setKnobs({ look: l })} onPattern={(p) => setKnobs({ pattern: p })} />
      <WindowColumn role="none">
        <NavigationWindow pattern={pattern} look={shown} windowId="compare" start={["network", "wifi", "net-home"]} width={940} height={660} testID="hn" />
        <Note>{NOTE}</Note>
      </WindowColumn>
    </Stage>
  );
};

export const HeaderNavigationCompare = entry("Header navigation (compare)", () => <Compare />,
  { group: GROUP, size: [1276, 800], db: FIXTURE, keywords: ["back", "breadcrumbs", "settings"] });

export const HeaderNavigationLooks = entry("Header navigation: the looks, scrolled (compare)", () => (
  <Grid role="none">
    {LOOKS.map(({ id, label, look }) => (
      <Labelled key={id} role="none">
        <Caption>{label}</Caption>
        <NavigationWindow pattern="back" look={look} windowId={`look-${id}`} start={["network", "wifi", "net-home"]} width={720} height={460} isInitiallyAtEnd testID={`hn-${id}`} />
      </Labelled>
    ))}
  </Grid>
), { group: GROUP, size: [1536, 1060], db: FIXTURE, keywords: ["back", "breadcrumbs", "settings"] });

export const HeaderNavigationMaterials = entry("Header navigation: under the header (compare)", () => (
  <Grid role="none">
    {MATERIALS.map(({ value, label }) => (
      <Labelled key={value} role="none">
        <Caption>{label}</Caption>
        <NavigationWindow pattern="back" look={{ ...PROPOSED, material: value }} windowId={`material-${value}`} start={["network", "wifi", "net-home"]} width={720} height={460} isInitiallyAtEnd testID={`hn-${value}`} />
      </Labelled>
    ))}
  </Grid>
), { group: GROUP, size: [1536, 1060], db: FIXTURE, keywords: ["back", "breadcrumbs", "settings"] });
