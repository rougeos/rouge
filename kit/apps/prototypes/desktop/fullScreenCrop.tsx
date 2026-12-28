// The black over an app in full screen (T1639). The desktop's rounded corners are there as on the
// desktop. The menu bar comes down with the top two hung from its lower edge, as one thing, and
// crops the app, which does not move. With Reduce Motion nothing travels: bar and corners fade where
// they are.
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

// Away, the corners hung from it are at the screen's top edge.
const Moving = tiwi.view`
  absolute
  inset-x-0
  h-7

  ${{
    at: {
      away: `
        -top-7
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
      <CropCorner side="start" at="bar" />
      <CropCorner side="end" at="bar" />
    </>
  );

  const below = (
    <>
      <CropCorner side="start" at="bottom" />
      <CropCorner side="end" at="bottom" />
    </>
  );

  if (isReduced) {
    return (
      <>
        <CropCorner side="start" at="top" />
        <CropCorner side="end" at="top" />
        {below}
        {isShown ? (
          <Fading key="fading" role="none" testID="full-screen-bar">
            {children}
            {corners}
          </Fading>
        ) : null}
      </>
    );
  }
  return (
    <>
      {below}
      <Moving key="moving" role="none" testID="full-screen-bar" $at={isShown ? "down" : "away"}>
        {children}
        {corners}
      </Moving>
    </>
  );
};
