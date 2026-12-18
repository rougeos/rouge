// The Materials desktop under the screen's corners (T133, corners.ts), with the switches under it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl } from "@rouge-kit/components";
import { BAR_FITS, CORNER_CHOICES, barFrame, type BarFit, type CornerChoice } from "../desktop/screen-corners.ts";
import { ScreenMask } from "../desktop/screenMask.tsx";
import { useDesktopSwitches, DESKTOP_H, DESKTOP_W } from "./desktop.ts";
import { MaterialsDesktop } from "./materialsDesktop.tsx";
import { CORNER_SCENES, MATERIALS_BAR, scenePlaces, type CornerScene } from "./corners.ts";

//
// Constants.
//

/** How the windows move (T135, docs/drags.md): following the pointer on the interface thread (the
 *  default), or only through the app's answer. */
const DRAGGING: { value: "follows" | "app"; label: string }[] = [{ value: "follows", label: "Follows the pointer" }, { value: "app", label: "Through the app" }];

//
// Props.
//

interface CornersDesktopProps {
  /** The menu bar's and the dock's paint. */
  readonly bar?: Record<string, unknown>;
  readonly corner: CornerChoice;
  readonly fit: BarFit;
  readonly scene: CornerScene;
  readonly onCorner: (v: CornerChoice) => void;
  readonly onFit: (v: BarFit) => void;
  readonly onScene: (v: CornerScene) => void;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Controls = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-center
  gap-4
`;

const Control = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

/** The Materials desktop under the screen's corners, with the switches under it. */
export const CornersDesktop: FC<CornersDesktopProps> = props => {
  const { bar, corner, fit, scene, onCorner, onFit, onScene } = props;
  const frame = barFrame(corner, fit, MATERIALS_BAR);
  const places = scenePlaces(scene, frame);
  // Held here, not in the desktop: a new case draws the desktop again from scratch, and a new
  // corner can too (the mask around it comes and goes), and the other switches must stay.
  const switches = useDesktopSwitches();
  return (
    <Layout>
      <ScreenMask corner={corner} w={DESKTOP_W} h={DESKTOP_H}>
        {/* A new case starts the windows over from its places. */}
        <MaterialsDesktop key={scene} bar={bar} barFrame={frame} windows={places} switches={switches} />
      </ScreenMask>
      <Controls>
        <Control>
          <Label>Screen corners</Label>
          <SegmentedControl options={CORNER_CHOICES} value={corner} onChange={onCorner} label="Screen corners" size="small" testID="corners-radius" />
        </Control>
        <Control>
          <Label>Top bar</Label>
          <SegmentedControl options={BAR_FITS} value={fit} onChange={onFit} label="Top bar" size="small" isDisabled={corner === "square"} testID="corners-bar" />
        </Control>
        <Control>
          <Label>Case</Label>
          <SegmentedControl options={CORNER_SCENES} value={scene} onChange={onScene} label="Case" size="small" testID="corners-case" />
        </Control>
        <Control>
          <Label>Dragging</Label>
          <SegmentedControl options={DRAGGING} value={switches.follow ? "follows" : "app"} onChange={(v) => switches.setFollow(v === "follows")}
            label="Dragging" size="small" testID="desk-dragging" />
        </Control>
      </Controls>
    </Layout>
  );
};
