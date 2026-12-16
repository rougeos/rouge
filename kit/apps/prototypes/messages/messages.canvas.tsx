// The Messages prototype on the canvas: the window at a realistic size on its fixture database,
// a short conversation, and a search. Each entry gets a fresh database from the fixture when it
// is opened, so what was sent is gone on the next visit.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Messages } from "./Messages.tsx";
import { FIXTURE, NOW } from "./fixture.ts";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const GROUP = "Prototypes/Messages";

const FAKE = "What is fake: the people and messages are a fixture database (sixteen conversations, one of 600 messages over two months), read through live queries; the time is fixed when the entry opens and runs on from there; the other side is a timer that answers each message after a moment with the next of a few canned replies; nothing is sent anywhere; New Message and the details are not built.";

export const Main = entry("Messages", () => (
  <view className="flex flex-col gap-3">
    <Messages />
    <Note className="w-[980px]">{`Try: write in the field and press Return: the message joins the thread and its conversation moves to the top of the list in the same frame, and a reply follows; a conversation opens at its end and is read; scrolled up in the long one, a reply leaves the view where it is; the search filters by name and by what was said. ${FAKE}`}</Note>
  </view>
), { group: GROUP, size: [1028, 800], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Short = entry("Messages: a short conversation, a draft", () => (
  <Messages start={2} initialDraft="See you at seven, I'll bring the" />
), { group: GROUP, size: [1028, 688], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Ours = entry("Messages: our bubbles (compare)", () => (
  <view className="flex flex-col gap-3">
    <Note className="w-[1784px]">For the owner to choose. Our messages in the accent with white text (as the reference's accented controls; the white on the light accent is below 3:1), or monochrome on the inverse ink, as the primary text button is (D63). Theirs are on fill-2 in both. Bubbles, their 18 pt continuous corners, the 420 pt width and the spacing are ours.</Note>
    <view className="flex flex-row gap-6">
      <Messages start={4} width={880} height={520} testID="messages-accent" />
      <Messages start={4} width={880} height={520} ours="ink" testID="messages-ink" />
    </view>
  </view>
), { group: GROUP, size: [1832, 640], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Search = entry("Messages: a search, and one with no matches", () => (
  <view className="flex flex-col gap-12">
    <Messages initialSearch="stove" height={300} testID="messages-search" />
    <Messages initialSearch="zebra" start={null} height={300} testID="messages-nomatch" />
  </view>
), { group: GROUP, size: [1028, 696], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
