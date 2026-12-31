// One invented window (T801), on its desktop or as its picture in the overview: the same window, made
// smaller on its way, as the compositor would draw it. It travels on the standard motion's Move (D229).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { WindowFrame } from "@rouge-kit/components";
import { OverviewWindowBody } from "./overviewWindowBody.tsx";
import type { OpenWindow, Rect } from "./world.ts";

//
// Props.
//

interface OverviewWindowProps {
  readonly window: OpenWindow;
  /** Its picture's place in the overview; undefined for a window on its desktop. */
  readonly picture: Rect | undefined;
  readonly isActive: boolean;
  /** The person opened it just now: it did not come with the prototype. */
  readonly isNew: boolean;
  /** Undefined in a still picture. */
  readonly onPress: (() => void) | undefined;
  /** Its red light, pressed on the desktop. */
  readonly onClose: () => void;
}

//
// Style.
//

const Travel = tiwi.view`
  absolute
  motion-move
`;

const Opening = tiwi.view`
  ${{
    entering: "enter-standard",
  }}
`;

const Cover = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const OverviewWindow: FC<OverviewWindowProps> = props => {
  const { window, picture, isActive, isNew, onPress, onClose } = props;
  const { id, app, title, rect, variant } = window;
  const [isEntering] = useState(isNew);
  const [x, y, w, h] = rect;
  const isPicture = picture !== undefined;

  return (
    <Travel role="none" style={{ abs: [0, 0], w, h, off: isPicture ? [picture[0], picture[1]] : [x, y], scale: isPicture ? picture[2] / w : 1, transformOrigin: "top left" }}>
      <Opening role="none" $entering={isEntering}>
        <WindowFrame title={title} width={w} height={h} isActive={isActive || isPicture} isMinimizable={false} testID={`overview-window-${id}`} onClose={onClose}>
          <OverviewWindowBody app={app} variant={variant} width={w} />
        </WindowFrame>
      </Opening>
      {onPress && (isPicture || !isActive) ? <Cover role="button" aria-label={t`Go to ${title}`} testID={`overview-press-${id}`} onPress={onPress} /> : null}
    </Travel>
  );
};
