// The header navigation on the canvas (T545). The first entry is a window to use, with a panel of
// controls at its left that changes the window's shape and the header's look as it is used
// (headerControls.tsx). The app in it is Settings, opened on a page three levels in and long enough to
// scroll under the header, or Messages, with the same header. The second entry has the ways to fill the
// window's toolbar one under the other, in both apps, at the size a small window has. Each entry gets a
// new database from the fixture when it is opened; the place each Settings window shows is a row in it.
//
// Knobs (for agents; the panel sets the same ones): app, shape, pattern, and look and toolbar (null: the
// entry's own). They live outside the entry, so a reload of this code keeps what the panel was set to.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { Messages } from "../messages/messages.tsx";
import { FIXTURE as MESSAGES, NOW } from "../messages/fixture.ts";
import { HeaderControls, type HeaderApp } from "./headerControls.tsx";
import { LOOKS, type HeaderLook } from "./headerLook.ts";
import { NavigationWindow, PATTERNS } from "./navigationWindow.tsx";
import { ARRANGEMENTS, SHAPES, type HeaderPattern, type ToolbarLook, type WindowShape } from "./windowShape.ts";

//
// Constants.
//

const GROUP = "Prototypes/Header navigation";

const FIXTURE = `CREATE TABLE page_places (window TEXT PRIMARY KEY, stack TEXT NOT NULL, at INTEGER NOT NULL);\n${MESSAGES}`;

/** What both entries show first: the look and the pattern the owner leans to (2026-12-23: "I kind of
 *  like the heading option combine d with the Back Names the Parent pattern (D), and with the soft
 *  header."). */
const LOOK = LOOKS.find((l) => l.id === "heading")!.look;
const PATTERN: HeaderPattern = "parent";

/** What the toolbar holds first: all that the owner asked to see in it, with the title centered. */
const TOOLBAR = ARRANGEMENTS.find((a) => a.id === "search")!.toolbar;

const NOTE = "Try: Back, then another network with a long name; DNS Servers, one level further in; Command-[ and Command-]. What is fake: every page, value and conversation is made up; the first button after the lights and the two at the end of the header are there to be looked at and do nothing.";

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
  w-[1640px]
`;

const Labelled = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  w-[800px]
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
  const { app, shape, pattern, look, toolbar } = useKnobs({
    app: knob<HeaderApp>("settings", ["settings", "messages"]),
    shape: knob<WindowShape>("toolbar", SHAPES.map((s) => s.value)),
    pattern: knob<HeaderPattern>(PATTERN, PATTERNS.map((p) => p.value)),
    look: knob<HeaderLook | null>(null),
    toolbar: knob<ToolbarLook | null>(null),
  });
  const preview = { look: look ?? LOOK, shape, toolbar: toolbar ?? TOOLBAR };
  const choose = (s: WindowShape) => setKnobs(s === "toolbar" && pattern === "path" ? { shape: s, pattern: PATTERN } : { shape: s });

  return (
    <Stage role="none">
      <HeaderControls app={app} shape={shape} look={preview.look} toolbar={preview.toolbar} pattern={pattern} testID="hn-controls"
        onApp={(a) => setKnobs({ app: a })} onShape={choose} onLook={(l) => setKnobs({ look: l })} onToolbar={(b) => setKnobs({ toolbar: b })} onPattern={(p) => setKnobs({ pattern: p })} />
      <WindowColumn role="none">
        {app === "messages" ? (
          <Messages headerPreview={preview} width={940} height={760} testID="hn-messages" />
        ) : (
          <NavigationWindow pattern={pattern} preview={preview} windowId="compare" start={["network", "wifi", "net-home"]} width={940} height={760} testID="hn" />
        )}
        <Note>{NOTE}</Note>
      </WindowColumn>
    </Stage>
  );
};

export const HeaderNavigationCompare = entry("Header navigation (compare)", () => <Compare />,
  { group: GROUP, size: [1276, 980], db: FIXTURE, now: NOW, keywords: ["back", "breadcrumbs", "settings"] });

export const HeaderNavigationToolbars = entry("Header navigation: in the toolbar (compare)", () => (
  <Grid role="none">
    {ARRANGEMENTS.flatMap(({ id, label, note, pattern, toolbar }) => [
      <Labelled key={id} role="none">
        <Caption>{`${label}. ${note}`}</Caption>
        <NavigationWindow pattern={pattern} preview={{ look: LOOK, shape: "toolbar", toolbar }} windowId={`toolbar-${id}`} start={["network", "wifi", "net-home"]} width={800} height={400} testID={`hn-${id}`} />
      </Labelled>,
      <Labelled key={`${id}-messages`} role="none">
        <Caption>{`${label}, in Messages`}</Caption>
        <Messages headerPreview={{ look: LOOK, shape: "toolbar", toolbar }} width={800} height={400} testID={`hn-${id}-messages`} />
      </Labelled>,
    ])}
  </Grid>
), { group: GROUP, size: [1688, 1420], db: FIXTURE, now: NOW, keywords: ["back", "toolbar", "traffic lights", "settings", "search"] });
