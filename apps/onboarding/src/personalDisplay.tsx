import { useRef, type FC, type ReactNode } from "react";
import { LeavingScreen, SIGN_IN } from "@rouge-kit/lock-look";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { overlayBoxes, type SystemChange } from "@rouge-kit/shell-menubar/overlay";
import { OverlayPill } from "@rouge-kit/shell-menubar/overlayPill";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface PersonalDisplayProps {
  readonly isLeaving: boolean;
  readonly isStill: boolean;
  readonly background: (width: number, height: number) => ReactNode;
  readonly change: SystemChange | undefined;
  readonly isShown: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Screen = tiwi.view`
  size-full
`;

const Front = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const PersonalDisplay: FC<PersonalDisplayProps> = props => {
  const { isLeaving, isStill, background, change, isShown, children } = props;
  const screen = useRef<HostNode>(null);
  const size = useViewSize(screen);
  const leaving = isLeaving ? { ...SIGN_IN, isReduced: isStill } : undefined;
  const { start, rest } = overlayBoxes(size?.width ?? 0, 28);
  return (
    <Screen ref={screen} role="none" aria-hidden={isLeaving}>
      {size ? (
        <LeavingScreen w={size.width} h={size.height} testID="personal-screen" leaving={leaving}>
          {() => ({
            background: background(size.width, size.height),
            content: (
              <Front role="none">
                {children}
                <OverlayPill change={change} isShown={isShown} from={start} to={rest} testID="personal-level" />
              </Front>
            ),
          })}
        </LeavingScreen>
      ) : undefined}
    </Screen>
  );
};
