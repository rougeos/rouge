// CrossFade: content that changes in place, the old leaving with a blur fade while the new arrives
// with one, where the old stood (T318; the owner, 2026-12-21, about the now-playing title: "The
// blurcrossfade is a good effect, we should have a standard control for this, other than animated
// number."). An exception to the rule of no motion for its changes only, as the animated number is
// (D201).
//
// How it is built. The content is one layer, keyed by the content's key: the text itself for a
// text, `contentKey` for an element. A change makes a new layer, which enters on a fade
// (`enter-fade`), while the old one is removed and leaves on the same fade (`exit-fade`); both blur
// as they fade (`blur-fade`, by size unless `blurFade` says otherwise), the blur trailing the fade
// (`blur-trail-3`: mostly faded before it blurs wide, as the animated number). The renderer draws a leaving
// element where it last stood, out of the layout, so the two cross in the same place. The first
// render draws the content at rest: only a layer made by a change enters. The box takes the new
// content's size on the design's `spring-settle` (`resize`), so what sits beside it slides rather
// than jumps. A change that arrives while a cross-fade plays (`whileChanging`; T342, the three are
// for the owner to choose one from): waits for it to end, then cross-fades to the latest content,
// skipping those in between (`wait`, the default for now); starts at once, the content that was
// arriving leaving from where it is (`interrupt`); or, while the arriving content is young
// (`youngMs`), takes its place in the same layer, which goes on fading in, and starts at once once it
// is older (`replace`: never more than one layer leaving and one arriving, the latest shown at
// once). Under reduced motion the renderer drops the blur and keeps a short fade.
import { useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Types.
//

// What was last drawn: read in a render, written once that render is committed, so a render React
// throws away changes nothing.
interface Drawn {
  readonly key: string;
  readonly children: ReactNode;
  readonly changedAt: number;
  readonly count: number;
  readonly isEntering: boolean;
}

//
// Props.
//

export interface CrossFadeProps {
  /** What is shown: a text, or any element. */
  readonly children: ReactNode;
  /** What says the content changed: a new key cross-fades to the new content. For a text, the
   *  text itself when absent; an element needs one (without it, it never cross-fades). */
  readonly contentKey?: string | number;
  /** Where the content sits in the box when the box is wider than it (a width given by the
   *  caller): at its start (the default), its center or its end, in the writing direction. */
  readonly align?: "start" | "center" | "end";
  /** How the box takes the new content's size: on a spring, so that what sits beside it slides
   *  (`animated`, the default), or at once (`instant`). The old content leaves where it stood
   *  either way. */
  readonly resize?: "animated" | "instant";
  /** The fade's length, in milliseconds; 250 when absent. */
  readonly duration?: 200 | 250 | 300;
  /** How much the content blurs as it fades: by its size (the default: an eighth of its smaller
   *  side, 2 to 12 points), a radius in points, or `none` for a plain cross-fade. */
  readonly blurFade?: "bySize" | "none" | 1 | 2 | 3 | 4 | 6 | 8 | 12;
  /** A change that arrives while a cross-fade plays: waits for it to end and then goes to the
   *  latest content (`wait`, the default), starts at once, the arriving content leaving from where
   *  it is (`interrupt`), or takes the arriving content's place while it is young and starts at
   *  once after (`replace`). */
  readonly whileChanging?: "wait" | "interrupt" | "replace";
  /** For `replace`: how long arriving content stays young, in milliseconds; half the fade when
   *  absent. */
  readonly youngMs?: number;
  /** Announce each change to assistive technology, as a status. Off by default. Either way only
   *  the content shown is read, never the leaving one. */
  readonly isLive?: boolean;
  /** The accessible name, for an element; a text is named by itself. */
  readonly label?: Text;
  /** One adjustment from the caller, such as a width or `grow`. */
  readonly className?: string;
  /** The box's test id. Each layer's is `<id>-<n>`, n counting the changes shown (0 the first). */
  readonly testID?: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center

  ${{
    align: {
      start: `justify-start`,
      center: `justify-center`,
      end: `justify-end`,
    },
    resize: {
      animated: `spring-settle`,
      instant: ``,
    },
  }}
`;

const Layer = tiwi(Row)`
  items-center
  exit-fade
  blur-trail-3
  ease-out

  ${{
    enter: `enter-fade`,
    duration: {
      ms200: `duration-200`,
      ms250: `duration-250`,
      ms300: `duration-300`,
    },
    blur: {
      bySize: `blur-fade`,
      none: `blur-fade-none`,
      pt1: `blur-fade-1`,
      pt2: `blur-fade-2`,
      pt3: `blur-fade-3`,
      pt4: `blur-fade-4`,
      pt6: `blur-fade-6`,
      pt8: `blur-fade-8`,
      pt12: `blur-fade-12`,
    },
  }}
`;

// A text shown: its size, ink and weight come from the text around it.
const Words = tiwi.text`
  truncate
`;

//
// Component.
//

export const CrossFade: FC<CrossFadeProps> = props => {
  const { children, contentKey, align = "start", resize = "animated", duration = 250, blurFade = "bySize", whileChanging = "wait", youngMs = duration / 2, isLive, label, className, testID } = props;
  const isText = typeof children === "string" || typeof children === "number";
  const key = contentKey === undefined ? (isText ? String(children) : "") : String(contentKey);
  const blur = typeof blurFade === "number" ? (`pt${blurFade}` as const) : blurFade;
  const drawn = useRef<Drawn | undefined>(undefined);
  // A change held back while a cross-fade plays is shown by a render this wakes.
  const [, setWake] = useState(0);
  const last = drawn.current;
  const isChange = last !== undefined && last.key !== key;
  const now = performance.now();
  const isHeld = isChange && whileChanging === "wait" && now - last.changedAt < duration;
  // A change that takes the place of young arriving content keeps its layer and its age.
  const isReplacing = isChange && whileChanging === "replace" && last.isEntering && now - last.changedAt < youngMs;
  // While a change is held, the content drawn stays the last one. Otherwise it is the content
  // given: a new layer for a change, the same layer (with its new children) when only the
  // children changed under the same key, or when a change takes a young arrival's place.
  const shown: Drawn = isHeld
    ? last
    : isChange && !isReplacing
      ? { key, children, changedAt: now, count: last.count + 1, isEntering: true }
      : { key, children, changedAt: last?.changedAt ?? -Infinity, count: last?.count ?? 0, isEntering: last?.isEntering ?? false };
  const shownText = typeof shown.children === "string" || typeof shown.children === "number" ? String(shown.children) : undefined;

  useLayoutEffect(() => {
    drawn.current = shown;
  });

  useEffect(() => {
    if (!isHeld) {
      return undefined;
    }
    const timer = setTimeout(() => setWake((n) => n + 1), Math.max(0, last.changedAt + duration - performance.now()) + 1);
    return () => clearTimeout(timer);
  });

  return (
    <Layout $align={align} $resize={resize} className={className} role={isLive ? "status" : undefined} aria-label={label ?? shownText} testID={testID}>
      <Layer key={shown.count} $enter={shown.isEntering} $duration={`ms${duration}`} $blur={blur} role="none" testID={testID && `${testID}-${shown.count}`}>
        {shownText === undefined ? shown.children : <Words role="none">{shownText}</Words>}
      </Layer>
    </Layout>
  );
};
