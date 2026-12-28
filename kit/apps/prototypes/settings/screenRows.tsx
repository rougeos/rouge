// What is set for one screen (T372): how large things are on it, where it stands, and what it shows. A
// setting a screen has not (a laptop's own panel does not turn) is not there.
import type { FC } from "react";
import { SectionRow, SectionRows, Select } from "@rouge-kit/components";
import { placedOf } from "./catalog.ts";
import type { ScreenLook } from "./screen-view.ts";
import { SettingRow } from "./settingRow.tsx";
import { SizePictures } from "./sizePictures.tsx";
import { SizeSample } from "./sizeSample.tsx";
import { SizeSlider } from "./sizeSlider.tsx";
import { strings } from "./strings.ts";
import type { SettingValue } from "./useSettingValues.ts";
import type { Rotation, ScreenInfo, ScreensController } from "./useScreens.ts";
import { useSystem } from "./useSystem.ts";

//
// Constants.
//

const SIZES = { page: SizePictures, tabs: SizeSlider, list: SizeSample } as const;
const ROTATIONS: readonly Rotation[] = [0, 90, 180, 270];
const SIDES = ["left", "right", "above", "below"] as const;

//
// Props.
//

interface ScreenRowsProps {
  readonly screen: ScreenInfo;
  readonly screens: ScreensController;
  readonly look: ScreenLook;
  readonly wallpaper: string;
  readonly accent: string;
  readonly isDark: boolean | undefined;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly markedId: string | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Component.
//

export const ScreenRows: FC<ScreenRowsProps> = props => {
  const { screen, screens, look, wallpaper, accent, isDark, values, markedId, testID, onChange } = props;
  const system = useSystem();
  const Size = SIZES[look];
  const main = screens.screens.find((s) => s.id === screens.mainId)!;
  const isMain = screen.id === main.id;
  const mirrorKey = `screen.${screen.id}.mirror`;
  const own = (id: string) => (
    <SettingRow setting={placedOf(id).setting} values={values} isMarked={markedId === id} testID={`${testID}-${id}`} onChange={onChange} onOpenApp={() => {}} />
  );

  return (
    <SectionRows>
      <SectionRow label={strings.displaySize} isWide isMarked={markedId === "display.scale"} testID={`${testID}-size`}>
        <Size screen={screen} wallpaper={wallpaper} accent={accent} isDark={isDark} testID={`${testID}-sizes`} onStep={(step) => screens.setStep(screen.id, step)} />
      </SectionRow>
      {!isMain && (
        <SectionRow label={strings.position} isLabelOfControl testID={`${testID}-position`}>
          <Select label={strings.position} value={screens.sideOfMain(screen.id)} options={SIDES.map((side) => ({ value: side, label: strings.besideMain(strings.sides[side], main.name) }))} testID={`${testID}-position-select`}
            onChange={(side) => screens.setSide(screen.id, side as (typeof SIDES)[number])} />
        </SectionRow>
      )}
      {screen.kind === "monitor" && (
        <SectionRow label={strings.rotation} isLabelOfControl testID={`${testID}-rotation`}>
          <Select label={strings.rotation} value={String(screen.rotation)} options={ROTATIONS.map((r) => ({ value: String(r), label: strings.rotations[r] }))} testID={`${testID}-rotation-select`}
            onChange={(r) => screens.setRotation(screen.id, Number(r) as Rotation)} />
        </SectionRow>
      )}
      {!isMain && (
        <SectionRow label={strings.shows} isLabelOfControl testID={`${testID}-mirror`}>
          <Select label={strings.shows} value={values.get(mirrorKey) === true ? "same" : "own"} testID={`${testID}-mirror-select`} onChange={(v) => onChange(mirrorKey, v === "same")}
            options={[{ value: "own", label: strings.ownWindows }, { value: "same", label: strings.sameAs(main.name) }]} />
        </SectionRow>
      )}
      {own("display.brightness")}
      {screen.kind === "laptop" && system.hasLightSensor && own("display.autoBrightness")}
      {own("display.refresh")}
      {own("display.color")}
    </SectionRows>
  );
};
