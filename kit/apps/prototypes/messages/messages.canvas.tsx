// The Messages prototype on the canvas: the window at a realistic size on its fixture database,
// a short conversation, and a search. Each entry gets a fresh database from the fixture when it
// is opened, so what was sent is gone on the next visit.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Messages } from "./messages.tsx";
import { FIXTURE, NOW } from "./fixture.ts";
import { LOOKS_NOTE, useLooks } from "../materials/look-choices.ts";
import { Looks } from "../materials/looks.tsx";
import { LookSwitches } from "../materials/lookSwitches.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Messages";

const FAKE = "What is fake: the people and messages are a fixture database (sixteen conversations, one of 600 messages over two months), read through live queries; the time is fixed when the entry opens and runs on from there; the other side is a timer that answers each message after a moment with the next of a few canned replies; nothing is sent anywhere; New Message is not built (its button, at the top of the sidebar, does nothing yet), nor are the details.";

//
// Style.
//

// A note as wide as what it is under: one window, or two 96 apart.
const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal

  ${{
    width: {
      window: "w-[980px]",
      apart: "w-[1856px]",
    },
  }}
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Stacked = tiwi.view`
  flex
  flex-col
  gap-12
`;

// Windows 96 apart, so that one's shadow does not fall on the other.
const Apart = tiwi.view`
  flex
  flex-row
  gap-24
`;

const Labelled = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

//
// Entries.
//

// The selection switches of T127 (materials/look-choices.ts) over the window: Today by default.
export const Main = entry("Messages", () => {
  const looks = useLooks();
  return (
  <Page>
    <LookSwitches looks={looks} testID="messages-looks" />
    <Looks looks={looks}><Messages /></Looks>
    <Note $width="window">{`The thread runs to the window's top under a translucent header with the open conversation's name; scrolled, the messages pass under it, blurred. Try: write in the field and press Return: the message joins the thread and its conversation moves to the top of the list in the same frame, and a reply follows; a conversation opens at its end and is read; scrolled up in the long one, a reply leaves the view where it is; the search filters by name and by what was said. Our bubbles are on a variant of the accent, as the reference app draws them: the accent at 30% in light and 60% in dark, with the primary text color (measured on the drawn pixels: 14.6:1 in light, 5.4:1 in dark). ${FAKE}`}</Note>
    <Note $width="window">{LOOKS_NOTE}</Note>
  </Page>
  );
}, { group: GROUP, size: [1028, 990], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Short = entry("Messages: a short conversation, a draft", () => (
  <Messages start={2} initialDraft="See you at seven, I'll bring the" />
), { group: GROUP, size: [1028, 688], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Search = entry("Messages: a search, and one with no matches", () => (
  <Stacked>
    <Messages initialSearch="stove" height={300} testID="messages-search" />
    <Messages initialSearch="zebra" start={null} height={300} testID="messages-nomatch" />
  </Stacked>
), { group: GROUP, size: [1028, 696], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Layouts = entry("Messages: window layout (compare)", () => (
  <Page>
    <Note $width="apart">The window's layout. Unified (the default now, after the reference app): one background, the chrome tone, behind the window's lights and the conversation list; the thread on a card inset 8 at the top, the end and the bottom, its corner 10, concentric with the window's 18, with a hairline, running under a translucent header that carries the conversation's name. Divided: the toolbar with the name over a line, the list on its own background beside a line. The windows are 96 apart so that one's shadow does not fall on the other.</Note>
    <Apart>
      <Labelled><Caption>Unified</Caption><Messages start={4} width={880} height={520} testID="messages-unified" /></Labelled>
      <Labelled><Caption>Divided</Caption><Messages start={4} width={880} height={520} layout="divided" testID="messages-divided" /></Labelled>
    </Apart>
  </Page>
), { group: GROUP, size: [1904, 640], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
