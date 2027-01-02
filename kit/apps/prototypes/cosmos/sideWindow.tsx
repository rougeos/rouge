// A window whose sidebar reaches its top: no bar, so that the page has the window's whole height.
// The window's three controls stand in the sidebar's first row (sideTop.tsx). The library's
// WindowFrame always draws a bar over its content, so the frame is drawn here, as WindowFrame draws
// a unified one and WindowContent its card.
//
// Hidden, the sidebar leaves the page the window's width. At the window's edge the pointer brings it
// back over the page, the window's controls with it, until it is off it. Those are two things: what
// is hidden slides out as the plain sidebar, and only what comes back at the edge is a card that
// floats, from its first moment to its last.
import { useState, type FC, type ReactNode } from "react";
import { Column, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SideWindowProps {
  readonly title: Text;
  readonly sidebar: ReactNode;
  readonly sidebarWidth: number;
  readonly isSidebarHidden: boolean;
  /** Hidden, and over the page now. */
  readonly isPeeking: boolean;
  /** The screen is the window's: it has no corners and no shadow, and the page alone no border. */
  readonly isFullScreen: boolean;
  readonly width: number;
  readonly height: number;
  readonly testID: string;
  readonly children: ReactNode;
  readonly onPeekingChange: (isPeeking: boolean) => void;
}

//
// Style.
//

const Shadow = tiwi.view`
  ${{
    windowed: `
      rounded-window
      corner-continuous
      shadow-window
    `,
  }}
`;

const Frame = tiwi(Row)`
  relative
  w-full
  h-full
  overflow-hidden
  bg-chrome

  ${{
    windowed: `
      rounded-window
      corner-continuous
      ring-[0.5px]
      ring-window-rim
    `,
  }}
`;

// The sidebar's place beside the page, or the page's margin.
const Room = tiwi.view`
  shrink-0
  motion-follow
`;

// Where the pointer has the sidebar: its edge while it is hidden, all of it while it is there.
const Reach = tiwi.view`
  absolute
  top-0
  bottom-0
  start-0
`;

const Pane = tiwi(Column)`
  absolute
  top-0
  bottom-0
  bg-chrome
  motion-follow

  ${{
    floating: `
      top-2
      bottom-2
      overflow-hidden
      rounded-window-card
      corner-continuous
      shadow-window
    `,
  }}
`;

const Card = tiwi(Column)`
  flex-1
  min-h-0
  overflow-hidden
  bg-window-content
  motion-follow

  ${{
    bordered: `
      rounded-window-card
      corner-continuous
      ring-[0.5px]
      ring-line-1
    `,
  }}
`;

//
// Constants.
//

/** The margin around the page's card. */
const MARGIN = 8;
/** How far outside the window the floating sidebar goes, so that none of its shadow is on the page. */
const SHADOW = 96;

//
// Component.
//

export const SideWindow: FC<SideWindowProps> = props => {
  const { title, sidebar, sidebarWidth, isSidebarHidden, isPeeking, isFullScreen, width, height, testID, children, onPeekingChange } = props;
  const isAway = isSidebarHidden && !isPeeking;
  const [isFloating, setIsFloating] = useState(isPeeking);
  // (A card that leaves stays a card until the sidebar is shown again.)
  if (isPeeking !== isFloating && (isPeeking || !isSidebarHidden)) {
    setIsFloating(isPeeking);
  }
  const margin = isFullScreen && isSidebarHidden ? 0 : MARGIN;

  return (
    <Shadow $windowed={!isFullScreen} style={{ w: width, h: height }}>
      <Frame role="window" $windowed={!isFullScreen} aria-label={title} testID={testID}>
        <Room role="none" style={{ w: isSidebarHidden ? margin : sidebarWidth }} />
        <Card role="none" $bordered={margin > 0} style={{ mt: margin, mb: margin, mr: margin }}>{children}</Card>
        <Reach role="none" style={{ w: isAway ? MARGIN : sidebarWidth + (isPeeking ? 2 * MARGIN : 0) }} onHoverChange={isOver => onPeekingChange(isSidebarHidden && isOver)}>
          <Pane role="none" $floating={isFloating} inert={isAway}
            style={{ w: sidebarWidth, ml: isAway ? -sidebarWidth - (isFloating ? SHADOW : 0) : isPeeking ? MARGIN : 0 }}>
            {sidebar}
          </Pane>
        </Reach>
      </Frame>
    </Shadow>
  );
};
