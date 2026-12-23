// The emoji picker's foot (T616): the selected emoji and its name, which the grid shows only as
// pictures, and the default skin tone. When an emoji's tones are open (Option-Return, or an
// Option-press on it), or the default tone's, the foot shows the six choices in their place:
// the arrows move among them, Return or a press takes one, Escape goes back.
//
// A new selection cross-fades with a blur (the owner, 2026-12-23: "Should crossblurfade the select
// emoji on the bar at the bottom"): the emoji and its name each in the library's CrossFade, so that
// a change of tone alone leaves the name still.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade, Pressable, Row, Tooltip } from "@rouge-kit/components";
import { Tr, t, select } from "@rouge-kit/intl";
import { TONES, withTone, type Emoji, type Tone } from "./emoji.ts";
import { EmojiGlyph } from "./emojiGlyph.tsx";

//
// Types.
//

/** Tones open for an emoji (to insert it in one) or for the default. */
export interface OpenTones {
  readonly emoji: Emoji;
  readonly purpose: "insert" | "default";
  /** The tone the arrows are on. */
  readonly tone: Tone;
}

//
// Constants.
//

/** Each tone's word, for its name. */
const LEVELS = ["none", "light", "mediumLight", "medium", "mediumDark", "dark"] as const;

/** What the default tone's button and choices show. */
export const TONE_SAMPLE: Emoji = { text: "✋", name: "Raised hand", keywords: [], category: "people", hasTones: true };

//
// Props.
//

interface EmojiFooterProps {
  /** The selected emoji, as drawn; none when nothing is found. */
  readonly selected: { readonly emoji: Emoji; readonly text: string } | undefined;
  readonly tones: OpenTones | undefined;
  readonly defaultTone: Tone;
  /** Offers the default tone (the comparison's "one default tone" and "both"). */
  readonly hasDefaultTone: boolean;
  readonly shouldDrawGlyphs: boolean;
  readonly testID: string;
  readonly onPressTone: (tone: Tone) => void;
  readonly onOpenDefaultTone: () => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  h-10
  gap-2
  px-3
  border-t
  border-line-1
`;

// One width for every emoji, so that the name beside it stays put; under the grid's first column.
const Shown = tiwi(CrossFade)`
  shrink-0
  w-8
  -ms-0.5
`;

// The place the name or the hint crosses in: the room left beside the emoji, whatever the words.
const Words = tiwi(CrossFade)`
  grow
  min-w-0
`;

const Name = tiwi.text`
  min-w-0
  text-sm
  text-primary
  truncate
`;

const Hint = tiwi.text`
  grow
  min-w-0
  text-xs
  text-secondary
  truncate
`;

const ToneButton = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  justify-center
  shrink-0
  w-7
  h-7
  rounded-md
  corner-continuous
  active:bg-fill-3
`;

const Choice = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  justify-center
  shrink-0
  w-7
  h-7
  rounded-md
  corner-continuous
  active:bg-fill-4

  ${{
    selected: `bg-fill-3`,
  }}
`;

//
// Component.
//

export const EmojiFooter: FC<EmojiFooterProps> = props => {
  const { selected, tones, defaultTone, hasDefaultTone, shouldDrawGlyphs, testID, onPressTone, onOpenDefaultTone } = props;

  if (tones) {
    return (
      <Layout role="radiogroup" aria-label={tones.purpose === "default" ? t`Default Skin Tone` : t`Skin Tones of ${tones.emoji.name}`} testID={`${testID}-tones`}>
        <Hint>{tones.purpose === "default" ? <Tr>Default tone</Tr> : <Tr>Tone</Tr>}</Hint>
        {TONES.map((tone) => {
          const level = LEVELS[tone];
          return (
            <Choice
              key={tone}
              label={t`${select(level, {
                none: "No skin tone",
                light: "Light skin tone",
                mediumLight: "Medium-light skin tone",
                medium: "Medium skin tone",
                mediumDark: "Medium-dark skin tone",
                dark: "Dark skin tone",
                other: "",
              })}`}
              isSelected={tone === tones.tone}
              testID={`${testID}-tone-${tone}`}
              $selected={tone === tones.tone}
              onPress={() => onPressTone(tone)}
            >
              <EmojiGlyph text={withTone(tones.emoji.text, tone)} name={tones.emoji.name} size="small" shouldDrawGlyphs={shouldDrawGlyphs} />
            </Choice>
          );
        })}
      </Layout>
    );
  }

  return (
    <Layout role="status" testID={testID}>
      {selected ? (
        <Shown contentKey={selected.text} align="center" resize="instant" testID={`${testID}-emoji`}>
          <EmojiGlyph text={selected.text} name={selected.emoji.name} size="large" shouldDrawGlyphs={shouldDrawGlyphs} />
        </Shown>
      ) : null}
      <Words contentKey={selected?.emoji.text ?? "none"} resize="instant" testID={`${testID}-name`}>
        {selected ? <Name>{selected.emoji.name}</Name> : <Hint><Tr>Try another word</Tr></Hint>}
      </Words>
      {hasDefaultTone ? (
        <Tooltip label={t`Default Skin Tone`} side="top">
          <ToneButton label={t`Default Skin Tone`} popup="dialog" testID={`${testID}-default-tone`} onPress={onOpenDefaultTone}>
            <EmojiGlyph text={withTone(TONE_SAMPLE.text, defaultTone)} name={TONE_SAMPLE.name} size="small" shouldDrawGlyphs={shouldDrawGlyphs} />
          </ToneButton>
        </Tooltip>
      ) : null}
    </Layout>
  );
};
