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
// content's size on the standard's Resize (`motion-resize`; `resize`), so what sits beside it slides
// rather than jumps. A change that arrives while a cross-fade plays waits for it to end, then cross-fades
// to the latest content, skipping those in between: at most one layer leaves while one arrives, it
// always ends on the latest, and in a stream of changes the most opaque layer never falls under
// about half (where one fade crosses the other). The one behaviour, chosen by the owner over
// starting at once and over replacing a young arrival (T342, 2026-12-22: "Ok yeah the held
// strategy is good. Ship it."). Under reduced motion the renderer drops the blur and keeps a short
// fade.
//
// It leaves in 0.25 s, as long as it takes to come, where the standard's exit is 0.2 s (D229): a
// written exception (T1596). The two layers cross, and with the shorter exit the more opaque of them
// would fall under half (to 0.44 by calculation, against 0.50) before the new one is there.
//
// `align` also says which point of the content stays put through a change. The renderer keeps a
// leaving element's place from its parent's start edge. A box that is as wide as its text and centered
// by what surrounds it has its start edge moved by a change, and took the old text along: it jumped
// sideways by half the difference of the two widths as the fade began (T545, seen by the owner in a
// window's centered title). So a centered layer's parent (`Anchor`) starts at the box's center, and
// one at the end has a parent that starts at the box's end: neither moves when the width changes, so
// both layers are drawn about the same point. The anchor's width is a share of the box's, which the
// layout measures as the content's own, so the box is still as wide as its content and no wider than
// its room.
//
// A text longer than the room it is given fades at its end, with no class from its author: the
// box, its layer and the text shrink (T547, found with a page's long title in a header, T545), so
// both layers of a change are cut to the box. An element does not shrink below its own size.
import { useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";
import { useLocale, type Text } from "@rouge-kit/intl";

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
  readonly language: string;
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
  /** Which point of the content stays put through a change, and where it sits in a box wider than
   *  it: its start (the default), its center or its end, in the writing direction. Give the side
   *  the text is aligned to where it stands: `center` for a title centered in its bar, `end` for a
   *  value at the end of its row. */
  readonly align?: "start" | "center" | "end";
  /** How the box takes the new content's size: on a spring, so that what sits beside it slides
   *  (`animated`, the default), or at once (`instant`). The old content leaves where it stood
   *  either way. */
  readonly resize?: "animated" | "instant";
  /** The fade's length, in milliseconds; 250 when absent. 600 is for a whole screen's background. */
  readonly duration?: 200 | 250 | 300 | 600;
  /** How much the content blurs as it fades: by its size (the default: an eighth of its smaller
   *  side, 2 to 12 points), a radius in points, or `none` for a plain cross-fade. */
  readonly blurFade?: "bySize" | "none" | 1 | 2 | 3 | 4 | 6 | 8 | 12;
  /** Announce each change to assistive technology, as a status. Off by default. Either way only
   *  the content shown is read, never the leaving one. */
  readonly isLive?: boolean;
  /** The accessible name, for an element; a text is named by itself. */
  readonly label?: Text;
  /** One adjustment from the caller, such as a width or `grow`. */
  readonly className?: string;
  /** The box's test id. Each layer's is `<id>-<n>`, n counting the changes shown (0 the first), and
   *  a text's is `<id>-<n>-text`. */
  readonly testID?: string;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink

  ${{
    resize: {
      animated: `motion-resize`,
      instant: ``,
    },
  }}
`;

const Layer = tiwi(Row)`
  items-center
  shrink
  exit-fade
  blur-trail-3
  ease-out

  ${{
    align: {
      start: ``,
      center: `
        w-[200%]
        shrink-0
        justify-center
      `,
      end: `
        w-full
        shrink-0
        justify-end
      `,
    },
    enter: `enter-fade`,
    duration: {
      ms200: `duration-200`,
      ms250: `duration-250`,
      ms300: `duration-300`,
      ms600: `duration-600`,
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

// The parent of a layer that keeps its center or its end: it starts at that point of the box. Twice the
// anchor's width is the box's for a centered one; one at the end stands past the box's end, and
// holds its layer before its own start (`Lead` on both sides).
const Anchor = tiwi(Row)`
  items-center
  justify-end

  ${{
    align: {
      center: `w-1/2`,
      end: `
        w-full
        shrink-0
      `,
    },
  }}
`;

// The room before an anchor, and after the layer of one at the end. Empty: it adds nothing to the
// box's width.
const Lead = tiwi.view`
  ${{
    align: {
      center: `w-1/2`,
      end: `
        w-full
        shrink-0
      `,
    },
  }}
`;

// A text shown: its size, ink and weight come from the text around it. One line, faded at its
// end when the box is narrower than it.
const Words = tiwi.text`
  truncate-fade
  min-w-0
  shrink
`;

//
// Component.
//

export const CrossFade: FC<CrossFadeProps> = props => {
  const { children, contentKey, align = "start", resize = "animated", duration = 250, blurFade = "bySize", isLive, label, className, testID } = props;
  const isText = typeof children === "string" || typeof children === "number";
  const key = contentKey === undefined ? (isText ? String(children) : "") : String(contentKey);
  const blur = typeof blurFade === "number" ? (`pt${blurFade}` as const) : blurFade;
  const drawn = useRef<Drawn | undefined>(undefined);
  // A change held back while a cross-fade plays is shown by a render this wakes.
  const [, setWake] = useState(0);
  // The same content in another language is not a change: it is drawn in its place, at once.
  const { language } = useLocale();
  const last = drawn.current;
  const isSameLanguage = last?.language === language;
  const isChange = last !== undefined && isSameLanguage && last.key !== key;
  const now = performance.now();
  const isHeld = isChange && now - last.changedAt < duration;
  // While a change is held, the content drawn stays the last one. Otherwise it is the content
  // given: a new layer for a change, the same layer (with its new children) when only the
  // children changed under the same key.
  const shown: Drawn = isHeld
    ? last
    : isChange
      ? { key, children, changedAt: now, count: last.count + 1, isEntering: true, language }
      : { key, children, changedAt: isSameLanguage ? last.changedAt : -Infinity, count: last?.count ?? 0, isEntering: isSameLanguage && last.isEntering, language };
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

  const layer = (
    <Layer key={shown.count} $align={align} $enter={shown.isEntering} $duration={`ms${duration}`} $blur={blur} role="none" testID={testID && `${testID}-${shown.count}`}>
      {shownText === undefined ? shown.children : <Words role="none" testID={testID && `${testID}-${shown.count}-text`}>{shownText}</Words>}
    </Layer>
  );

  return (
    <Layout $resize={resize} className={className} role={isLive ? "status" : undefined} aria-label={label ?? shownText} testID={testID}>
      {align === "start" ? (
        layer
      ) : (
        <>
          <Lead $align={align} role="none" />
          <Anchor $align={align} role="none">
            {layer}
            {align === "end" ? <Lead $align="end" role="none" /> : undefined}
          </Anchor>
        </>
      )}
    </Layout>
  );
};
