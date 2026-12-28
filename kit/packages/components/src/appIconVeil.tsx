// Over the icon of an app that does not answer: the icon darkened, with a spinner. It turns for 10
// seconds and then stays as a still sign, so that an app that never comes back does not keep a
// display drawing for as long as it hangs (T780).
import { useEffect, useState, type FC } from "react";
import { loaderCircle } from "@rouge-kit/icons";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { AppIconFile } from "@rouge-kit/system";
import { Icon } from "./icon.tsx";
import { useAppIconVeil } from "./useAppIconVeil.ts";

//
// Constants.
//

/** Whole turns, of a second each: it stops where it began, with no jump. */
const TURNS_MS = 10_000;

//
// Props.
//

interface AppIconVeilProps {
  /** The icon's file, where the veil takes the shape of its picture; undefined for the shape of our
   *  tile. */
  readonly file: AppIconFile | undefined;
  /** The side of the icon's box. */
  readonly size: number;
}

//
// Style.
//

const Shape = tiwi(Image)`
  absolute
  inset-0
  opacity-65
`;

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

export const AppIconVeil: FC<AppIconVeilProps> = props => {
  const { file, size } = props;
  const { image } = useAppIconVeil(file, size);
  const [isTurning, setIsTurning] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setIsTurning(false), TURNS_MS);
    return () => clearTimeout(timer);
  }, []);
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;

  return (
    <>
      {file === undefined ? <Tile role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }} />
        : image ? <Shape source={{ pixels: image }} isDecorative />
        : undefined}
      <Middle role="none">
        <Spinner role="none" $turning={isTurning ? "yes" : "no"}><Icon icon={loaderCircle} size={Math.round(tile * 0.5)} stroke={2.25} /></Spinner>
      </Middle>
    </>
  );
};
