// What an app has drawn of its window (T2905), at one size. When the window's size changes, the
// picture stays as it is, one point for one from the top start corner, and the box around it cuts
// it or shows the window's background beside it; when the app has drawn at the new size, the new
// picture fades in over the old one (State). Nothing is stretched and nothing is laid out at every
// frame: the compositor can do the same.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { WindowFrame } from "@rouge-kit/components";
import { HalvesContent, type Kind } from "./halvesContent.tsx";

// The layer is cut to the picture's own size, so that the frame's shadow inside it is not drawn:
// the box around casts the window's one shadow.

//
// Types.
//

interface Drawn {
  readonly id: number;
  readonly w: number;
  readonly h: number;
  readonly isIn: boolean;
}

//
// Constants.
//

/** How long the older picture stays under the newer one's fade. */
const FADED_MS = 260;

//
// Props.
//

interface HalvesPictureProps {
  readonly kind: Kind;
  readonly title: Text;
  readonly width: number;
  readonly height: number;
  /** The size the app had drawn at first. */
  readonly start: readonly [number, number];
  /** How long the app takes to draw at a new size. */
  readonly delay: number;
  readonly isActive: boolean;
  readonly fade: [number, number] | undefined;
  readonly testID: string;
}

//
// Style.
//

// Short of the picture by its frame's own light edge: a point at the side, two at the bottom.

const Layer = tiwi.view`
  absolute
  start-0
  top-0
  overflow-hidden
  motion-state
`;

// The picture's own round corners inside the box, filled: the compositor rounds a window itself,
// so an old picture has square corners there.
const Corner = tiwi.view`
  absolute
  size-[18px]

  ${{
    at: {
      topEnd: `
        end-0
        top-0
        bg-surface-2
      `,
      bottomStart: `
        start-0
        bottom-0
        bg-surface-1
      `,
      bottomEnd: `
        end-0
        bottom-0
        bg-surface-1
      `,
    },
  }}
`;

//
// Component.
//

export const HalvesPicture: FC<HalvesPictureProps> = props => {
  const { kind, title, width, height, start, delay, isActive, fade, testID } = props;
  const [layers, setLayers] = useState<Drawn[]>([{ id: 0, w: start[0], h: start[1], isIn: true }]);
  const next = useRef(1);
  const top = layers[layers.length - 1]!;
  useEffect(() => {
    if (top.w === width && top.h === height) {
      return;
    }
    const timer = setTimeout(() => {
      const id = next.current++;
      setLayers(l => [...l, { id, w: width, h: height, isIn: false }]);
    }, delay);
    return () => clearTimeout(timer);
  }, [width, height, delay, top.w, top.h]);
  useEffect(() => {
    if (!top.isIn) {
      const timer = setTimeout(() => setLayers(l => l.map(d => ({ ...d, isIn: true }))), 0);
      return () => clearTimeout(timer);
    }
    if (layers.length === 1) {
      return;
    }
    const timer = setTimeout(() => setLayers(l => l.slice(-1)), fade ? FADED_MS * 4 : FADED_MS);
    return () => clearTimeout(timer);
  }, [layers, top.isIn, fade]);

  return (
    <>
      {layers.map(d => (
        <Layer key={d.id} role="none" style={{ w: d.w - 1, h: d.h - 2, opacity: d.isIn ? 1 : 0 }} spring={fade}>
          <WindowFrame title={title} width={d.w} height={d.h} isActive={isActive} testID={d.id === top.id ? testID : undefined}>
            <HalvesContent kind={kind} />
          </WindowFrame>
          <Corner role="none" $at="bottomStart" />
          <Corner role="none" $at="bottomEnd" />
          <Corner role="none" $at="topEnd" />
        </Layer>
      ))}
    </>
  );
};
