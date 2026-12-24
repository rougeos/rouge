// The whole of a text that is drawn cut, shown as a tooltip while the pointer rests on it: a file's
// name in a table, a list or a grid of icons. It goes around the content and stands for every text
// in it, so that rows no React component draws have it too. A text that is not cut shows none.
//
// Nothing is kept up to date while the pointer moves: when it has rested for a tooltip's delay, the
// renderer is asked what is under it. While the tooltip shows it is asked again, so that the
// tooltip follows what a scroll or a change brings under a pointer that stays still, or closes.
import { native, type CutText, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { Column } from "./column.tsx";
import { TOOLTIP_DELAY_MS } from "./tooltip.tsx";
import { TooltipPanel } from "./tooltipPanel.tsx";

//
// Constants.
//

/** How often an open tooltip's text is looked at again. */
const RECHECK_MS = 200;

//
// Props.
//

export interface CutTextTooltipProps {
  /** False leaves the content as it is, with no element around it. */
  readonly isEnabled: boolean;
  /** One adjustment from the caller: `grow min-h-0` around content that fills its room and scrolls. */
  readonly className?: string;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

// Its content's size and no more, and it gives way as a cut text does: a text around which it goes
// stays where it was. Not `grow`, whose own size counts as none: a popover sized by its content
// would leave the names no height, and a row no width.
const Layout = tiwi(Column)`
  shrink
`;

//
// Component.
//

export const CutTextTooltip: FC<CutTextTooltipProps> = props => {
  const { isEnabled, className, testID, children } = props;
  const [cut, setCut] = useState<CutText | undefined>(undefined);
  const layout = useRef<HostNode>(null);
  const pointer = useRef<readonly [number, number]>([0, 0]);
  const rest = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const recheck = useRef<ReturnType<typeof setInterval> | undefined>(undefined);
  // Counts the pointer's rests: an answer to an earlier one is dropped.
  const rests = useRef(0);

  const leave = () => {
    clearTimeout(rest.current);
    // Here, not only as the tooltip goes, which React draws later: a look in between would ask at the
    // place the pointer has left, and bring the tooltip back.
    clearInterval(recheck.current);
    rests.current += 1;
    setCut(undefined);
  };
  const look = async () => {
    const asked = rests.current;
    const found = layout.current ? await native.cutText(layout.current, pointer.current) : undefined;
    if (asked === rests.current) {
      // The same answer is the same tooltip: nothing is rendered again.
      setCut(shown => JSON.stringify(shown) === JSON.stringify(found) ? shown : found);
    }
  };
  const move = (at: { readonly x: number; readonly y: number }) => {
    pointer.current = [at.x, at.y];
    if (cut) {
      const [left, top, width, height] = cut.rect;
      if (at.x >= left && at.x < left + width && at.y >= top && at.y < top + height) {
        return;
      }
    }
    leave();
    rest.current = setTimeout(look, TOOLTIP_DELAY_MS);
  };

  useEffect(() => () => clearTimeout(rest.current), []);
  useEffect(() => {
    if (!cut) {
      return;
    }
    const again = setInterval(look, RECHECK_MS);
    recheck.current = again;
    return () => clearInterval(again);
  }, [cut]);

  if (!isEnabled) {
    return children;
  }
  return (
    <Layout
      ref={layout}
      role="none"
      className={className}
      onPointerMove={move}
      onHoverChange={isOver => {
        if (!isOver) {
          leave();
        }
      }}
    >
      {children}
      {cut ? (
        <TooltipPanel
          label={cut.text}
          shortcut={undefined}
          place={{ at: [cut.rect[0], cut.rect[1] + cut.rect[3]], side: "bottom", align: "start" }}
          testID={`${testID}-tip`}
        />
      ) : undefined}
    </Layout>
  );
};
