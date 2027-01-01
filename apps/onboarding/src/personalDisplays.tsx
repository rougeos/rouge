import type { FC, ReactNode } from "react";
import { ShellSurface } from "@rouge-kit/react";
import { PersonalDisplay } from "./personalDisplay.tsx";
import { usePersonalDisplays } from "./usePersonalDisplays.ts";

//
// Props.
//

interface PersonalDisplaysProps {
  readonly isLeaving: boolean;
  readonly isStill: boolean;
  readonly background: (width: number, height: number) => ReactNode;
  readonly children: ReactNode;
}

//
// Component.
//

// The account and the choices live above the displays. Only the panel moves when the main display goes.
export const PersonalDisplays: FC<PersonalDisplaysProps> = props => {
  const { isLeaving, isStill, background, children } = props;
  const { displays, change, isShown } = usePersonalDisplays();
  return (
    <>
      {displays.map((display, index) => {
        const isMain = index === 0;
        const takesInput = isMain && !isLeaving;
        return (
          <ShellSurface key={display} name={`personal-setup-${display}`} display={display} isDisplayRequired
            level="aboveWindows" keyboard={takesInput ? "whileShown" : "never"} pointer={takesInput ? "all" : "none"}>
            <PersonalDisplay isLeaving={isLeaving} isStill={isStill} background={background} change={isMain ? change : undefined}
              isShown={takesInput && isShown}>
              {isMain ? children : undefined}
            </PersonalDisplay>
          </ShellSurface>
        );
      })}
    </>
  );
};
