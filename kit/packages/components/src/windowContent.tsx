// The window's content area (windowFrame.tsx). Divided, the rest of the window; unified, a
// rounded card inset 8 px at the right and the bottom (and at the left without a sidebar), on
// the window-content colour (white, #040404 in dark; T061; divided keeps the frame's surface-1),
// its corner concentric with the window's: the window radius less the inset, 10
// (`rounded-window-card`), with a 0.5 px line-1 hairline (a ring, taking no room) unless a
// preview leaves it out. In the app's own window it is what the window's first size is worked out
// from (`<Window initialContentSize>`): the element says that it is the window's content.
import { tiwi } from "@rouge-kit/style";
import { useContext, type FC, type ReactNode } from "react";
import { OnMaterial } from "./material-context.ts";
import { AppWindowContext, useWindowLayout, WindowCardContext, WindowChromePreviewContext } from "./window-context.ts";

//
// Props.
//

export interface WindowContentProps {
  /** No sidebar is beside it, so in the unified layout it is inset at the left as well. */
  readonly isAlone?: boolean;
  readonly testID?: string;
  readonly children?: ReactNode;
}

//
// Style.
//

const Content = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  min-h-0

  ${{
    layout: {
      divided: "bg-surface-1",
      unified: `
        me-2
        mb-2
        rounded-window-card
        corner-continuous
        bg-window-content
        overflow-hidden
      `,
      full: `
        bg-window-content
        border-s
        border-line-1
        overflow-hidden
      `,
    },
    line: `
      ring-[0.5px]
      ring-line-1
    `,
    alone: "ms-2",
    $defaultVariants: {
      layout: "divided",
    },
  }}
`;

//
// Component.
//

export const WindowContent: FC<WindowContentProps> = props => {
  const { isAlone = false, testID, children } = props;
  const layout = useWindowLayout();
  const preview = useContext(WindowChromePreviewContext);
  const isInAppWindow = useContext(AppWindowContext);
  const isUnified = layout === "unified";
  const isFull = isUnified && preview === "no-card";
  return (
    <Content role="none" isWindowContent={isInAppWindow} $layout={isFull ? "full" : layout} $line={isUnified && !isFull && preview !== "no-card-line"} $alone={isAlone && isUnified && !isFull} testID={testID}>
      <WindowCardContext.Provider value={isUnified}>
        <OnMaterial.Provider value={false}>{children}</OnMaterial.Provider>
      </WindowCardContext.Provider>
    </Content>
  );
};
