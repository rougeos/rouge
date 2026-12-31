// Over the icon of an app that does not answer: its tile darkened, with a spinner. It turns for 10
// seconds and then stays as a still sign, so that an app that never comes back does not keep a
// display drawing for as long as it hangs (T780).
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Spinner, type SpinnerSize } from "./spinner.tsx";

//
// Constants.
//

/** Whole turns, of a second each: it stops where it began, with no jump. */
const TURNS_MS = 10_000;

/** The spinner's sizes, the largest first: the largest that is no wider than half the tile is drawn. */
const SIZES: readonly SpinnerSize[] = [32, 20, 16, 12];

//
// Props.
//

interface AppIconVeilProps {
  /** The side of the icon's box. */
  readonly size: number;
}

//
// Style.
//

const Tile = tiwi.view`
  absolute
  corner-continuous
  bg-black/65
`;

const Middle = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
  text-white
`;

//
// Component.
//

export const AppIconVeil: FC<AppIconVeilProps> = props => {
  const { size } = props;
  const [isTurning, setIsTurning] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsTurning(false), TURNS_MS);
    return () => clearTimeout(timer);
  }, []);
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;

  return (
    <>
      <Tile role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }} />
      <Middle role="none">
        <Spinner size={SIZES.find(side => side <= tile / 2) ?? 12} isImmediate isStill={!isTurning} isDecorative />
      </Middle>
    </>
  );
};
