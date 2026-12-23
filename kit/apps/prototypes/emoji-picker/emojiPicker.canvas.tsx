// The emoji picker put to the owner (T616; the study and the proposal are
// kit/docs/proposals/emoji-picker.md). Over made-up data: about 370 emoji with names and
// keywords written for this prototype, and a database of what was used before.
//
// The emoji are drawn with the font the platform falls back to: on a Mac, the system's own; on
// Linux, the build machine's, when it has one. A picture (`kit-canvas snapshot`, which the
// checks also run over the prototypes) draws a stand-in instead, the first letter of the name in
// a circle and the tone's number, so that no maker's emoji artwork enters a picture that is kept
// or uploaded. So does any run on a CI runner (CI set), where the first-frame check keeps a live
// frame that failed and uploads it with the logs. Set KIT_EMOJI_GLYPHS=font to draw the emoji in
// a picture of your own, under the gitignored build folder, never in a check's.
import { useMemo, useState, type FC, type ReactNode } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import type { Drawing } from "./emoji.ts";
import { EmojiPicker, type ToneChoice } from "./emojiPicker.tsx";
import { MessageComposer } from "./messageComposer.tsx";
import { SCHEMA, useEmojiPicker } from "./useEmojiPicker.ts";
import { fullCatalog, seeded } from "./fullCatalog.ts";
import { buildIndex, search } from "./search.ts";

//
// Types.
//

interface Option<V> {
  readonly value: V;
  readonly label: string;
}

//
// Constants.
//

const GROUP = "Prototypes/Emoji picker";

// What was used before: the most used first, the last a month ago.
const USED = ["👍", "😂", "❤️", "🙏", "🎉", "😊", "🔥", "✅", "👀", "😭", "🤔", "🥳", "💯", "👋", "✨", "😅", "🚀", "☕"];
const DAY = 24 * 3600 * 1000;
const LATEST = Date.parse("2026-01-15T09:30:00Z");
const FIXTURE = `${SCHEMA}
  ${USED.map((text, i) => `INSERT INTO emoji_uses (text, count, last_used) VALUES ('${text}', ${40 - 2 * i}, ${LATEST - i * 2 * DAY});`).join("\n  ")}`;

const TONE_CHOICES: readonly Option<ToneChoice>[] = [
  { value: "default", label: "One default tone" },
  { value: "emoji", label: "A tone for each emoji" },
  { value: "both", label: "Both" },
];

const PLACES: readonly Option<"top" | "bottom">[] = [
  { value: "bottom", label: "Categories at the foot" },
  { value: "top", label: "Categories under the search" },
];

const AFTER: readonly Option<"close" | "stay">[] = [
  { value: "close", label: "Closes after an insert" },
  { value: "stay", label: "Stays open" },
];

const FIELD_PLACES: readonly Option<"top" | "bottom">[] = [
  { value: "top", label: "Field near the top" },
  { value: "bottom", label: "Field near the bottom" },
];

// Every emoji the runtime knows, with made-up words: the picker at its real size.
const FULL = fullCatalog();
const FULL_FAKES: readonly Fake[] = [
  fake(useEmojiPicker, (onInsert) => ({
    catalog: FULL,
    frequent: [],
    uses: new Map(),
    defaultTone: 0,
    tones: new Map(),
    insert: (_emoji, text) => onInsert(text),
    setDefaultTone: () => {},
  })),
];

//
// Props.
//

interface CompareProps<V extends string> {
  readonly label: string;
  readonly options: readonly Option<V>[];
  readonly render: (value: V) => ReactNode;
}

interface PickerProps {
  readonly query?: string;
  readonly toneChoice?: ToneChoice;
  readonly categoryPlace?: "top" | "bottom";
  readonly isShowingTones?: boolean;
  /** Drawn with the font tried, beside the platform's (the entry that compares them). */
  readonly isTrialFont?: boolean;
  readonly onInsert?: (text: string) => void;
}

//
// Style.
//

const Stage = tiwi(Column)`
  items-center
  gap-4
`;

const Side = tiwi(Row)`
  items-start
  gap-6
`;

const Labeled = tiwi(Column)`
  items-center
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Window = tiwi(Column)`
  w-[560px]
  h-[520px]
  p-4
  rounded-xl
  corner-continuous
  bg-surface-2
  dark:bg-surface-1
  border-hairline
  border-line-1

  ${{
    place: {
      top: `justify-start`,
      bottom: `justify-end`,
    },
  }}
`;

const Inserted = tiwi.text`
  w-[400px]
  text-xs
  text-secondary
  text-center
`;

//
// Component.
//

/** Draws the emoji, but in a picture and on a CI runner, whose first-frame check keeps a live
 *  frame when it fails (see the file's head). `KIT_EMOJI_GLYPHS=font` draws them anyway, for a
 *  picture kept under the gitignored build folder only. */
const drawing = (): Drawing => (process.env.KIT_EMOJI_GLYPHS === "font" || (!isSnapshot() && !process.env.CI) ? "system" : "standIn");

/** The canvas was started with the font tried (KIT_FONT_CODE; see the entry that compares). */
const hasTrialFont = (): boolean => (process.env.KIT_FONT_CODE ?? "").endsWith("Noto-3D-system.ttf");

/** A choice for the owner: a switch over one picker on the canvas; every option side by side in
 *  a picture, so that one picture shows the whole question. */
function Compare<V extends string>(props: CompareProps<V>) {
  const { label, options, render } = props;
  const [value, setValue] = useState(options[0].value);

  if (isSnapshot()) {
    return (
      <Side role="none">
        {options.map((o) => (
          <Labeled key={o.value} role="none">
            <Caption>{o.label}</Caption>
            {render(o.value)}
          </Labeled>
        ))}
      </Side>
    );
  }
  return (
    <Stage role="none">
      <SegmentedControl label={label} options={options.map((o) => ({ value: o.value, label: o.label }))} value={value} onChange={setValue} />
      {render(value)}
    </Stage>
  );
}

const Picker: FC<PickerProps> = props => {
  const { query, toneChoice = "both", categoryPlace = "bottom", isShowingTones, isTrialFont, onInsert = () => {} } = props;
  return (
    <EmojiPicker
      defaultQuery={query}
      toneChoice={toneChoice}
      categoryPlace={categoryPlace}
      afterInsert="stay"
      drawing={isTrialFont && drawing() === "system" ? "trial" : drawing()}
      isInitiallyShowingTones={isShowingTones}
      anchor={undefined}
      testID="emoji-picker"
      onInsert={onInsert}
      onClose={() => {}}
    />
  );
};

export const Alone = entry("Emoji picker", () => {
  const [last, setLast] = useState("");
  return (
    <Stage role="none">
      <Picker onInsert={setLast} />
      <Inserted>{last === "" ? "Return or a press inserts; the line says what was inserted." : `Inserted: ${last}`}</Inserted>
    </Stage>
  );
}, { group: GROUP, size: [420, 530], db: FIXTURE, keywords: ["emoji", "character viewer"] });

export const Searching = entry("Emoji picker: a search, \"heart\"", () => <Picker query="heart" />,
  { group: GROUP, size: [420, 530], db: FIXTURE, keywords: ["emoji"] });

export const NothingFound = entry("Emoji picker: nothing found", () => <Picker query="zebra crossing" />,
  { group: GROUP, size: [420, 530], db: FIXTURE, keywords: ["emoji"] });

export const AtTheCaret = entry("Emoji picker: at the caret in a message field", () => {
  const [place, setPlace] = useState<"top" | "bottom">("top");
  return (
    <Stage role="none">
      {isSnapshot() ? null : (
        <SegmentedControl label="Where the field is" options={FIELD_PLACES.map((o) => ({ value: o.value, label: o.label }))} value={place} onChange={setPlace} />
      )}
      <Window role="none" $place={place}>
        <MessageComposer key={place} defaultText="See you at the station at six " toneChoice="both" afterInsert="close" drawing={drawing()} isInitiallyOpen={isSnapshot()} isModal={!isSnapshot()} pickerSide={place === "top" ? "bottom" : "top"} testID="composer" />
      </Window>
    </Stage>
  );
}, { group: GROUP, size: [640, 620], db: FIXTURE, keywords: ["emoji"] });

export const NearTheBottom = entry("Emoji picker: at a caret near the window's foot", () => (
  <Window role="none" $place="bottom">
    <MessageComposer defaultText="On my way " toneChoice="both" afterInsert="close" drawing={drawing()} isInitiallyOpen={isSnapshot()} isModal={!isSnapshot()} pickerSide="top" testID="composer-foot" />
  </Window>
), { group: GROUP, size: [640, 580], db: FIXTURE, keywords: ["emoji"] });

// The font tried is Noto 3D (T131, SIL Open Font License 1.1), a build with its 48 and 96 px
// images at 84%, so that a standard face is the size of the Mac's: the candidate for the system's
// emoji font, not artwork of ours. The emoji font is one
// for the whole process, so the font tried comes in the code font's role: the window is started
// with KIT_FONT_CODE naming its file (build/preview.env, read by dev/focus-mac on this branch
// only). The file is never tracked.
export const Fonts = entry("Emoji picker: the Mac's emoji and ours, side by side", () => (
  <Side role="none">
    <Labeled role="none">
      <Caption>The Mac's emoji</Caption>
      <Picker />
    </Labeled>
    <Labeled role="none">
      <Caption>Noto 3D, the candidate for ours</Caption>
      {hasTrialFont() || drawing() === "standIn" ? <Picker isTrialFont /> : <Inserted>Close this window and open the preview again: it was started without the font.</Inserted>}
    </Labeled>
  </Side>
), { group: GROUP, size: [780, 545], padding: 24, db: FIXTURE, keywords: ["emoji", "noto"] });

export const Tones = entry("Emoji picker: skin tones (compare)", () => (
  <Compare label="Skin tones" options={TONE_CHOICES} render={(toneChoice) => <Picker key={toneChoice} toneChoice={toneChoice} isShowingTones={isSnapshot()} />} />
), { group: GROUP, size: [1140, 545], padding: 24, db: `${FIXTURE}\n  INSERT INTO emoji_settings (id, default_tone) VALUES (1, 3);\n  INSERT INTO emoji_tones (text, tone) VALUES ('👋', 5);`, keywords: ["emoji"] });

export const Categories = entry("Emoji picker: where the categories sit (compare)", () => (
  <Compare label="Categories" options={PLACES} render={(place) => <Picker categoryPlace={place} />} />
), { group: GROUP, size: [780, 545], db: FIXTURE, keywords: ["emoji"] });

export const AfterInsert = entry("Emoji picker: after an insert (compare)", () => (
  <Compare label="After an insert" options={AFTER} render={(after) => (
    <Window role="none" $place="top">
      <MessageComposer key={after} defaultText="Lunch? " toneChoice="both" afterInsert={after} drawing={drawing()} isInitiallyOpen={isSnapshot()} isModal={!isSnapshot()} testID={`composer-${after}`} />
    </Window>
  )} />
), { group: GROUP, size: [1200, 620], padding: 24, db: FIXTURE, keywords: ["emoji"] });

export const Full = entry("Emoji picker: every emoji, made-up names", () => {
  // A keystroke's search over the whole catalog, measured here, in this process.
  const measured = useMemo(() => {
    const index = buildIndex(FULL);
    const random = seeded(3);
    const words = FULL.flatMap((e) => e.keywords);
    const times: number[] = [];
    for (let i = 0; i < 60; i++) {
      const word = words[Math.floor(random() * words.length)];
      for (let n = 1; n <= word.length; n++) {
        const start = performance.now();
        search(index, word.slice(0, n), new Map());
        times.push(performance.now() - start);
      }
    }
    times.sort((a, b) => a - b);
    return { median: times[Math.floor(times.length / 2)].toFixed(2), p95: times[Math.floor(times.length * 0.95)].toFixed(2) };
  }, []);
  return (
    <Fakes fakes={FULL_FAKES}>
      <Stage role="none">
        <Picker />
        <Inserted>{`${FULL.length} emoji, the tones as emoji of their own.`}</Inserted>
        <Inserted>{`A keystroke's search here: median ${measured.median} ms, 95th percentile ${measured.p95} ms.`}</Inserted>
      </Stage>
    </Fakes>
  );
}, { group: GROUP, size: [460, 570], keywords: ["emoji"] });
