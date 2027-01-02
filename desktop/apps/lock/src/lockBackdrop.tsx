// One of the gallery's backgrounds (T3174; docs/scenes.md, "The gallery") where the gold stands, over the
// whole display. Nothing picks one yet: only the canvas's entry of them all.
import type { FC } from "react";
import { SceneView } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CORNERS } from "./lockGold.tsx";

//
// Constants.
//

/** As over the gold. */
const VEIL = 0.3;

//
// Props.
//

interface LockBackdropProps {
  readonly w: number;
  readonly h: number;
  /** The scene's name. */
  readonly name: string;
  readonly isMoving: boolean;
  /** As the gold's: its time is the computer's clock, so that the program that takes over has the same
   *  moment. */
  readonly isSharedClock: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
`;

// A scene is not told the appearance: one of each, and the one that is not drawn costs nothing.
const Light = tiwi.view`
  absolute
  w-full
  h-full
  dark:hidden
`;

const Dark = tiwi.view`
  absolute
  w-full
  h-full
  hidden
  dark:flex
`;

//
// Component.
//

export const LockBackdrop: FC<LockBackdropProps> = props => {
  const { w, h, name, isMoving, isSharedClock } = props;
  const params = { hold: isMoving ? 0 : 1, sharedClock: isSharedClock ? 1 : 0, veil: VEIL, cornerRadius: CORNERS };

  return (
    <Layout role="none" testID="lock-backdrop" style={{ abs: [0, 0], w, h }}>
      <Light role="none">
        <SceneView name={name} params={{ ...params, dark: 0 }} />
      </Light>
      <Dark role="none">
        <SceneView name={name} params={{ ...params, dark: 1 }} />
      </Dark>
    </Layout>
  );
};
