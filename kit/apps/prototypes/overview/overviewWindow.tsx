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
  /** Which of its app's windows it is. */
  readonly variant: number;
  readonly isActive: boolean;
  /** It opened just now, and not with the prototype. */
  readonly isNew: boolean;
  readonly onPress: () => void;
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
  const { window, picture, variant, isActive, isNew, onPress } = props;
  const { id, app, title, rect } = window;
  const [isEntering] = useState(isNew);
  const [x, y, w, h] = rect;
  const isPicture = picture !== undefined;

  return (
    <Travel role="none" style={{ abs: [0, 0], w, h, off: isPicture ? [picture[0], picture[1]] : [x, y], scale: isPicture ? picture[2] / w : 1, transformOrigin: "top left" }}>
      <Opening role="none" $entering={isEntering}>
        <WindowFrame title={title} width={w} height={h} isActive={isActive || isPicture} testID={`overview-window-${id}`}>
          <OverviewWindowBody app={app} variant={variant} width={w} />
        </WindowFrame>
      </Opening>
      {isPicture || !isActive ? <Cover role="button" aria-label={t`Go to ${title}`} testID={`overview-press-${id}`} onPress={onPress} /> : null}
    </Travel>
  );
};
