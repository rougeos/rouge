// The black that comes down over an app in full screen (T1639): the menu bar and, hung from its
// lower edge, the desktop's two rounded corners, as one thing. It crops the app, which does not move.
// With Reduce Motion nothing travels: bar and corners fade where they are.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { CropCorner } from "./cropCorner.tsx";

//
// Props.
//

interface FullScreenCropProps {
  readonly isShown: boolean;
  /** Reduce Motion: a fade in place. */
  readonly isReduced: boolean;
  /** The bar. */
  readonly children: ReactNode;
}

//
// Style.
//

// Away, the corners' lowest points are above the screen's top edge too.
const Moving = tiwi.view`
  absolute
  inset-x-0
  h-7

  ${{
    at: {
      away: `
        -top-12
        motion-move-out
      `,
      down: `
        top-0
        motion-move
      `,
    },
  }}
`;

const Fading = tiwi.view`
  absolute
  inset-x-0
  top-0
  h-7
  enter-fade
  exit-fade
  duration-150
`;

//
// Component.
//

export const FullScreenCrop: FC<FullScreenCropProps> = props => {
  const { isShown, isReduced, children } = props;
  const corners = (
    <>
      <CropCorner side="start" />
      <CropCorner side="end" />
    </>
  );

  if (isReduced) {
    return isShown ? (
      <Fading key="fading" role="none" testID="full-screen-bar">
        {children}
        {corners}
      </Fading>
    ) : null;
  }
  return (
    <Moving key="moving" role="none" testID="full-screen-bar" $at={isShown ? "down" : "away"}>
      {children}
      {corners}
    </Moving>
  );
};
