// A movement known to the pixel, for `kit-canvas film`'s check (../film.check.mjs): a block that
// slides into its place in 400 ms at an even pace, when the track is pressed or as the entry appears.
// (An entrance with `ease-linear` is drawn at that pace exactly; a change of an element that is
// already there moves on a spring.)
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface GliderProps {
  readonly isThereAtOnce: boolean;
}

//
// Style.
//

const Track = tiwi.view`
  w-60
  h-10
  flex
  flex-row
  items-center
`;

const Block = tiwi.view`
  w-40
  h-10
  bg-blue-500
  enter-slide-left
  duration-400
  ease-linear
`;

//
// Component.
//

const Glider: FC<GliderProps> = props => {
  const { isThereAtOnce } = props;
  const [isShown, setIsShown] = useState(isThereAtOnce);
  return (
    <Track testID="track" role="button" aria-label="Go" onPress={() => setIsShown(true)}>
      {isShown ? <Block testID="block" /> : null}
    </Track>
  );
};

//
// Entries.
//

export const Pressed = entry("Pressed", () => <Glider isThereAtOnce={false} />, { group: "Film", size: "content" });

export const Appearing = entry("Appearing", () => <Glider isThereAtOnce />, { group: "Film", size: "content" });
