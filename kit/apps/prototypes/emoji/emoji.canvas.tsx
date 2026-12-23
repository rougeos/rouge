// The emoji trial on the canvas (T131): a dev-only trial on its branch, not to land as it is. The
// emoji fonts compared are files outside the repository, given when the canvas starts
// (KIT_DEV_EMOJI_FONTS, label=path pairs; build/t131 of the worktree), and drawn by our renderer:
// the review page's 130 emoji at five sizes, sequences and the newest additions, running text, text
// fields and a conversation, on six pages that each fit the canvas. The switch at the top of each
// makes another font the emoji font, for every page.
// What is fake: the messages and the text are made up.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, TextArea, TextInput } from "@rouge-kit/components";
import { EmojiBubble } from "./emojiBubble.tsx";
import { EmojiRuns } from "./emojiRuns.tsx";
import { EmojiTrial } from "./emojiTrial.tsx";
import { NEWEST, NEWEST_VS16, SAMPLE, SEQUENCES } from "./sample.ts";

//
// Constants.
//

const GROUP = "Prototypes/Emoji";

const ALL_SEQUENCES = [...SEQUENCES, NEWEST, NEWEST_VS16];

const PARAGRAPH = "Running text at the interface's size: the review is on Thursday 📅, so bring the notes 📝 and the numbers 📊. Lunch is pizza 🍕 or tacos 🌮; the team voted 👍🏽👍🏻👍🏿 and one 🤔. The flight lands at 6 ✈️ and the hotel 🏨 is near the river 🌊. Keycaps 1️⃣2️⃣3️⃣, a flag 🇯🇵, a family 👨‍👩‍👧‍👦, a new one 🫪, and a heart ❤️ beside ♥ and ❤.";

const FIELD = "Select across these: Aa 👍🏽 🇫🇷 👩‍💻 xy 1️⃣ 🫶🏿 end";

const MESSAGES: readonly { text: string; isMine: boolean; isEmojiOnly: boolean }[] = [
  { text: "Are we still on for Saturday? 🏕️", isMine: false, isEmojiOnly: false },
  { text: "Yes! 🙌", isMine: true, isEmojiOnly: false },
  { text: "🔥🔥🔥", isMine: false, isEmojiOnly: true },
  { text: "I'll bring the tent ⛺ and the stove; can you get food 🥖🧀🍎?", isMine: true, isEmojiOnly: false },
  { text: "👍🏾", isMine: false, isEmojiOnly: true },
  { text: "Weather says ☀️ then 🌧️ on Sunday, so pack a jacket 🧥", isMine: false, isEmojiOnly: false },
  { text: "😅", isMine: true, isEmojiOnly: true },
  { text: "Leaving at 8 🚗💨 see you there 👋", isMine: true, isEmojiOnly: false },
];

//
// Style.
//

const Section = tiwi(Column)`
  gap-3
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  w-[420px]
  whitespace-normal
  text-sm
  font-semibold
  text-primary
`;

const Paragraph = tiwi.text`
  w-[420px]
  whitespace-normal
  text-primary
`;

const Columns = tiwi(Row)`
  gap-12
  items-start
`;

const FieldCell = tiwi(Column)`
  w-[420px]
  gap-3
`;

const Conversation = tiwi(Column)`
  w-[560px]
  gap-2
  p-4
  rounded-xl
  corner-continuous
  bg-fill-1
`;

//
// Entries.
//

export const Trial = entry("Emoji: Noto 3D and Noto Color, drawn by us", () => (
  <EmojiTrial>
    <Section>
      <Title>The review page's 130, at 13 pt</Title>
      <EmojiRuns groups={SAMPLE} size="pt13" />
    </Section>
    <Section>
      <Title>At 16 pt</Title>
      <EmojiRuns groups={SAMPLE} size="pt16" />
    </Section>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const Medium = entry("Emoji: drawn by us, at 20 and 28 pt", () => (
  <EmojiTrial>
    <Section>
      <Title>The review page's 130, at 20 pt</Title>
      <EmojiRuns groups={SAMPLE} size="pt20" />
    </Section>
    <Section>
      <Title>At 28 pt</Title>
      <EmojiRuns groups={SAMPLE} size="pt28" />
    </Section>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const Large = entry("Emoji: drawn by us, at 64 pt", () => (
  <EmojiTrial>
    <Section>
      <Title>The review page's 130, at 64 pt (the newest are on the page of Emoji 18.0)</Title>
      <EmojiRuns groups={SAMPLE.slice(0, 9)} size="pt64" />
    </Section>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const Sequences = entry("Emoji: drawn by us, sequences", () => (
  <EmojiTrial>
    <Section>
      <Title>Sequences and the newest, at 20 pt</Title>
      <EmojiRuns groups={ALL_SEQUENCES} size="pt20" />
    </Section>
    <Section>
      <Title>At 64 pt</Title>
      <EmojiRuns groups={SEQUENCES.slice(0, 4)} size="pt64" />
    </Section>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const Newest = entry("Emoji: drawn by us, flags, keycaps and Emoji 18.0", () => (
  <EmojiTrial>
    <Section>
      <Title>At 64 pt</Title>
      <EmojiRuns groups={[...SEQUENCES.slice(4), ...SAMPLE.slice(9), NEWEST, NEWEST_VS16]} size="pt64" />
    </Section>
  </EmojiTrial>
), { group: GROUP, size: "content" });

export const InText = entry("Emoji: drawn by us, in text, fields and a conversation", () => (
  <EmojiTrial>
    <Columns>
      <FieldCell>
        <Title>Running text</Title>
        <Paragraph>{PARAGRAPH}</Paragraph>
        <Note>Text fields: click in one, then select across the emoji (Shift and the arrow keys, or drag).</Note>
        <TextInput label="Emoji in a field" defaultValue={FIELD} spelling="off" shouldAutoFocus />
        <TextArea label="Emoji in a text area" defaultValue={PARAGRAPH} minLines={7} maxLines={7} spelling="off" />
      </FieldCell>
      <Section>
        <Title>A conversation</Title>
        <Conversation>
          {MESSAGES.map((m) => (
            <EmojiBubble key={m.text} text={m.text} isMine={m.isMine} isEmojiOnly={m.isEmojiOnly} />
          ))}
        </Conversation>
      </Section>
    </Columns>
  </EmojiTrial>
), { group: GROUP, size: "content" });
