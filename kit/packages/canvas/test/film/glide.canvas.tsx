// A movement known to the pixel, for `kit-canvas film`'s check (../film.check.mjs): a square that
// crosses 200 points in 400 ms at an even pace, when it is pressed or as it appears.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface GliderProps {
  readonly isLeavingAtOnce: boolean;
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

const Square = tiwi.view`
  size-10
  bg-blue-500
  transition
  duration-[400ms]
  ease-linear
`;

const FarSquare = tiwi(Square)`
  translate-x-[200px]
`;

//
// Component.
//

const Glider: FC<GliderProps> = props => {
  const { isLeavingAtOnce } = props;
  const [isFar, setIsFar] = useState(false);
  useEffect(() => { if (isLeavingAtOnce) setIsFar(true); }, [isLeavingAtOnce]);
  const Shown = isFar ? FarSquare : Square;
  return (
    <Track testID="track" role="button" aria-label="Go" onPress={() => setIsFar(true)}>
      <Shown testID="square" />
    </Track>
  );
};

//
// Entries.
//

export const Pressed = entry("Pressed", () => <Glider isLeavingAtOnce={false} />, { group: "Film", size: "content" });

export const Appearing = entry("Appearing", () => <Glider isLeavingAtOnce />, { group: "Film", size: "content" });
