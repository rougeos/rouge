// One window of the title-bar entry (T828): an app under the desktop's own title bar, put together
// as our compositor does it from the shell painter's pieces: the bar (28 points high) with its
// three controls and the title over it, the app's content under it, the window's shadow around
// both, and the corners cut.
//
// The bar and the shadow are drawn in one appearance and the app in another: today the compositor
// is not told how such an app is drawn, so a dark one has light's bar and shadow (T812).
//
// The light line just inside a window's edge is part of the bar's pieces, so today it stops where
// the bar does. `hasLineAllRound` carries it on around the app's content.
import { tiwi } from "@rouge-kit/style";
import type { FC, ReactNode } from "react";
import { BarPiece } from "../../shell-painter/src/barPiece.tsx";
import { ButtonPiece } from "../../shell-painter/src/buttonPiece.tsx";
import { TitlePiece } from "../../shell-painter/src/titlePiece.tsx";

//
// Constants.
//

const CONTROLS = ["close", "minimize", "zoom"] as const;

//
// Props.
//

interface BarredWindowProps {
  readonly title: string;
  /** The app is drawn dark. */
  readonly isAppDark: boolean;
  /** The desktop draws the bar and the shadow dark. */
  readonly isBarDark: boolean;
  /** The light line inside the edge goes on around the app's content. */
  readonly hasLineAllRound: boolean;
  /** The window has focus. */
  readonly isActive: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Shadow = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

const Clip = tiwi.view`
  relative
  w-full
  h-full
  rounded-window
  corner-continuous
  overflow-hidden
`;

const Bar = tiwi.view`
  relative
  w-full
  h-[28px]
  flex-row
`;

const BarEnd = tiwi.view`
  relative
  w-[18px]
  h-full
  overflow-hidden
`;

const BarMiddle = tiwi.view`
  relative
  flex-1
  h-full
  overflow-hidden
`;

const Controls = tiwi.view`
  absolute
  top-[7px]
  start-[8px]
  flex-row
  gap-[6px]
`;

const Control = tiwi.view`
  w-[14px]
  h-[14px]
`;

const Title = tiwi.view`
  absolute
  inset-y-0
  start-[72px]
  end-[72px]
`;

const App = tiwi.view`
  w-full
  flex-1
`;

// What is under the bar, where the bar's own line is not.
const UnderBar = tiwi.view`
  absolute
  top-[28px]
  bottom-0
  inset-x-0
  overflow-hidden
`;

const Line = tiwi.view`
  absolute
  -top-[28px]
  bottom-0
  inset-x-0
  rounded-window
  corner-continuous
  border-hairline
  border-window-rim
`;

//
// Component.
//

export const BarredWindow: FC<BarredWindowProps> = props => {
  const { title, isAppDark, isBarDark, hasLineAllRound, isActive, children } = props;

  return (
    <Shadow appearance={isBarDark ? "dark" : "light"} $focus={isActive ? "active" : "inactive"}>
      <Clip>
        <Bar>
          <BarEnd><BarPiece part="start" /></BarEnd>
          <BarMiddle><BarPiece part="middle" /></BarMiddle>
          <BarEnd><BarPiece part="end" /></BarEnd>
          <Controls>
            {CONTROLS.map(button => (
              <Control key={button}><ButtonPiece button={button} look={isActive ? "normal" : "inactive"} /></Control>
            ))}
          </Controls>
          <Title><TitlePiece title={title} isActive={isActive} /></Title>
        </Bar>
        <App appearance={isAppDark ? "dark" : "light"}>{children}</App>
        {hasLineAllRound ? <UnderBar><Line /></UnderBar> : undefined}
      </Clip>
    </Shadow>
  );
};
