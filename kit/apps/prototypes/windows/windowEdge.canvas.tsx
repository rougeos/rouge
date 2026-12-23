// Window edge: an app window over another (compare), T622. The owner, on a laptop in light mode:
// "On the window with a title bar, the shadow does its job and it properly stands out from the
// window behind it. With the other window, that's not the case, and the two windows almost blend
// with one another at the top."
//
// Three candidates of this round were withdrawn (2026-12-23): the owner likes the windows of the
// wallpaper tint round instead (T612), "with the border", and dark's "double border, light and
// dark". This entry draws no candidate of its own: it shows that edge, and light's double line as
// T612 tries it, on app windows with no title bar, beside today's (edgeWindow.tsx). The light one
// is not settled; nothing outside this entry changes until it is.
//
// The knob `edge` (the switch on the page sets it): "today", "border" or "double". The hidden
// entries in Lab are the same scene, one for each, for pictures.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Column, SegmentedControl } from "@rouge-kit/components";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { EdgeScene } from "./edgeScene.tsx";
import type { WindowEdge } from "./edgeWindow.tsx";

//
// Constants.
//

const EDGES: { value: WindowEdge; label: Text }[] = [
  { value: "today", label: t`Today` },
  { value: "border", label: t`Border` },
  { value: "double", label: t`Double in Light` },
];
const DATA = { db: `${FILES}\n${MESSAGES}`, now: NOW };
const STILL = { ...DATA, group: "Lab/Fixtures", size: "content" as const, padding: 24, hidden: true };

//
// Style.
//

const Page = tiwi(Column)`
  w-[1000px]
  items-start
  gap-4
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const WindowEdgeSwitch: FC = () => {
  const { edge } = useKnobs({ edge: knob<WindowEdge>("double", ["today", "border", "double"]) });

  return (
    <Page>
      <SegmentedControl label={t`Window edge`} options={EDGES} value={edge} testID="we-edge" onChange={v => setKnobs({ edge: v })} />
      <EdgeScene edge={edge} testID="we" />
      <Note>
        <Tr>Two app windows with no title bar from the compositor. Today: no line at the edge, and in dark the light shadow, since the compositor asks for no other. Border: the edge of the windows in the wallpaper tint round, a hairline inside the edge, and in dark a black line outside it. Double in Light: light has both lines too, a dark one outside and a white one inside. Look at the front window's top edge over the sidebar behind it.</Tr>
      </Note>
    </Page>
  );
};

//
// Entries.
//

export const WindowEdgeEntry = entry("Window edge: an app window over another (compare)", () => <WindowEdgeSwitch />, {
  ...DATA, group: "Prototypes/Windows", size: "content", padding: 24,
});

export const EdgeToday = entry("Window edge: still, today", () => <EdgeScene edge="today" testID="we-today" />, STILL);
export const EdgeBorder = entry("Window edge: still, border", () => <EdgeScene edge="border" testID="we-border" />, STILL);
export const EdgeDouble = entry("Window edge: still, double in light", () => <EdgeScene edge="double" testID="we-double" />, STILL);
