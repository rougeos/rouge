// Over an app's icon while the app cannot be used (T780, T662): the icon darkened, with a spinner. It
// turns for 10 seconds and then stays as a still sign, so that an app that never comes back does not
// keep the dock drawing for as long as it hangs.
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { loaderCircle } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";

//
// Constants.
//

/** Whole turns, of a second each: it stops where it began, with no jump. */
const TURNS_MS = 10_000;

//
// Props.
//

interface DockAppVeilProps {
  readonly tile: number;
  readonly testID: string;
}

//
// Style.
//

// The drawn icons' own corner, a little under a quarter of the tile.
const Veil = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  corner-continuous
  bg-black/65
  text-white
`;

const Spinner = tiwi.view`
  ${{
    turning: {
      no: "",
      yes: "animate-spin",
    },
  }}
`;

//
// Component.
//

export const DockAppVeil: FC<DockAppVeilProps> = props => {
  const { tile, testID } = props;
  const [isTurning, setIsTurning] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsTurning(false), TURNS_MS);
    return () => clearTimeout(timer);
  }, []);

  return (
    <Veil role="none" testID={testID} style={{ abs: [0, 0], w: tile, h: tile, radius: tile * 0.235 }}>
      <Spinner role="none" $turning={isTurning ? "yes" : "no"}><Icon icon={loaderCircle} size={Math.round(tile * 0.46)} stroke={2.25} /></Spinner>
    </Veil>
  );
};
