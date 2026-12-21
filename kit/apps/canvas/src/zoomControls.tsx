// The stage's zoom in a toolbar: out, the scale (and the current zoom when it is between the
// steps), in. The keys are in each control's tooltip. Used by the canvas window's toolbar and the
// focused canvas's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { IconButton, Row, Select, Tooltip } from "@rouge-kit/components";
import { zoomIn, zoomOut } from "@rouge-kit/icons";

//
// Constants.
//

const SCALES = [0.5, 1, 1.5, 2, 4];
const percent = (s: number) => `${Math.round(s * 100)}%`;

//
// Props.
//

interface ZoomControlsProps {
  readonly scale: number;
  readonly onScale: (s: number) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-1
`;

//
// Component.
//

export const ZoomControls: FC<ZoomControlsProps> = props => {
  const { scale, onScale } = props;
  const scales = SCALES.includes(scale) ? SCALES : [...SCALES, scale].sort((a, b) => a - b);
  const step = (dir: 1 | -1) => {
    const next = dir > 0 ? SCALES.find((v) => v > scale + 1e-6) : [...SCALES].reverse().find((v) => v < scale - 1e-6);
    if (next !== undefined) {
      onScale(next);
    }
  };
  return (
    <Layout>
      <Tooltip label="Zoom Out (−)"><IconButton testID="zoom-out" icon={zoomOut} label="Zoom Out" isBare onPress={() => step(-1)} isDisabled={scale <= SCALES[0]!} /></Tooltip>
      <Select testID="scale" label="Zoom" options={scales.map((v) => ({ value: String(v), label: percent(v) }))} value={String(scale)} onChange={(v) => onScale(Number(v))} width={76} />
      <Tooltip label="Zoom In (+)"><IconButton testID="zoom-in" icon={zoomIn} label="Zoom In" isBare onPress={() => step(1)} isDisabled={scale >= SCALES[SCALES.length - 1]!} /></Tooltip>
    </Layout>
  );
};
