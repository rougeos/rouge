// CrossFade: content that changes in place, the old leaving with a blur fade while the new arrives
// with one, where the old stood (T318; the owner, 2026-12-21, about the now-playing title: "The
// blurcrossfade is a good effect, we should have a standard control for this, other than animated
// number."). An exception to the rule of no motion for its changes only, as the animated number is
// (D201).
//
// How it is built. The content is one layer, keyed by the content's key: the text itself for a
// text, `contentKey` for an element. A change makes a new layer, which enters on a fade
// (`enter-fade`), while the old one is removed and leaves on the same fade (`exit-fade`); both blur
// as they fade (`blur-fade`, by size unless `blurFade` says otherwise). The renderer draws a leaving
// element where it last stood, out of the layout, so the two cross in the same place. The first
// render draws the content at rest: only a layer made by a change enters. The box takes the new
// content's size on the design's `spring-settle` (`resize`), so what sits beside it slides rather
// than jumps. Every change starts at once, also one that comes while a cross-fade plays: the content
// that was arriving leaves from where it is, so the latest content is the one coming in from the
// frame after its change (T342: a change held until the fade in progress had ended made quick
// changes lag; the owner, 2026-12-21: "more glitchy than it was before ... It was way better
// before."). Under reduced motion the renderer drops the blur and keeps a short fade.
import { useLayoutEffect, useRef, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";

//
// Types.
//

// What was last drawn: read in a render, written once that render is committed, so a render React
// throws away changes nothing.
interface Drawn {
  readonly key: string;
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
  /** Announce each change to assistive technology, as a status. Off by default. Either way only
   *  the content shown is read, never the leaving one. */
  readonly isLive?: boolean;
  /** The accessible name, for an element; a text is named by itself. */
  readonly label?: string;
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
  const { children, contentKey, align = "start", resize = "animated", duration = 250, blurFade = "bySize", isLive, label, className, testID } = props;
  const isText = typeof children === "string" || typeof children === "number";
  const key = contentKey === undefined ? (isText ? String(children) : "") : String(contentKey);
  const blur = typeof blurFade === "number" ? (`pt${blurFade}` as const) : blurFade;
  const drawn = useRef<Drawn | undefined>(undefined);
  const last = drawn.current;
  // A new layer for a change; the same layer, with its new children, when only the children
  // changed under the same key.
  const shown: Drawn = last !== undefined && last.key !== key
    ? { key, count: last.count + 1, isEntering: true }
    : { key, count: last?.count ?? 0, isEntering: last?.isEntering ?? false };
  const shownText = isText ? String(children) : undefined;

  useLayoutEffect(() => {
    drawn.current = shown;
  });

  return (
    <Layout $align={align} $resize={resize} className={className} role={isLive ? "status" : undefined} aria-label={label ?? shownText} testID={testID}>
      <Layer key={shown.count} $enter={shown.isEntering} $duration={`ms${duration}`} $blur={blur} role="none" testID={testID && `${testID}-${shown.count}`}>
        {shownText === undefined ? children : <Words role="none">{shownText}</Words>}
      </Layer>
    </Layout>
  );
};
