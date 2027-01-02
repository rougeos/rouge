// The Screen page (T372). It follows what is connected (owner, 2026-12-29: "let's go for a mix of A and
// C. But it will reconfigure based on the situation"): with several screens, the arrangement and a list
// of them, each gone into; with one, its settings right on the page.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Section, SectionRow, Select } from "@rouge-kit/components";
import { placedOf } from "./catalog.ts";
import { ScreenPicture } from "./screenPicture.tsx";
import { ScreenRows } from "./screenRows.tsx";
import { ScreenStage } from "./screenStage.tsx";
import { ScreenViewContext } from "./screen-view.ts";
import { MarkedSpot } from "./markedSpot.tsx";
import { SettingRow } from "./settingRow.tsx";
import { strings } from "./strings.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { ScreensContext } from "./useScreens.ts";

//
// Props.
//

interface ScreenPageProps {
  readonly wallpaper: string;
  readonly accent: string;
  readonly isDark: boolean | undefined;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly markedId: string | undefined;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const StageRow = tiwi.view`
  w-full
  p-3
`;

const Thumb = tiwi.view`
  flex
  items-center
  justify-center
  w-14
  h-10
`;

//
// Component.
//

export const ScreenPage: FC<ScreenPageProps> = props => {
  const { wallpaper, accent, isDark, values, markedId, testID, onChange } = props;
  const screens = useContext(ScreensContext)!;
  const { shownId, onShow } = useContext(ScreenViewContext);
  const hasSeveral = screens.screens.length > 1;
  const shown = screens.screens.find((s) => s.id === shownId);
  const main = screens.screens.find((s) => s.id === screens.mainId)!;

  const setting = (id: string) => (
    <MarkedSpot key={id} isMarked={markedId === id}>
      <SettingRow setting={placedOf(id).setting} values={values} isMarked={markedId === id} testID={`${testID}-${id}`} onChange={onChange} onOpenApp={() => {}} />
    </MarkedSpot>
  );
  const rowsOf = (screen: typeof main) => (
    <ScreenRows screen={screen} screens={screens} wallpaper={wallpaper} accent={accent} isDark={isDark} values={values} markedId={markedId} testID={`${testID}-${screen.id}`} onChange={onChange} />
  );
  const forAll = (
    <Section title={hasSeveral ? strings.allScreens : undefined} testID={`${testID}-all`}>
      {setting("appearance.textSize")}
      {setting("display.night")}
      {values.get("display.night") === true && setting("display.nightSchedule")}
    </Section>
  );

  if (!hasSeveral || shown != null) {
    return <>
      <Section testID={`${testID}-one`}>{rowsOf(shown ?? main)}</Section>
      {!hasSeveral && forAll}
    </>;
  }
  return <>
    <Section title={strings.arrangement} note={strings.arrangementNote} testID={`${testID}-arrangement`}>
      <StageRow role="none">
        <ScreenStage screens={screens} height={220} wallpaper={wallpaper} accent={accent} isDark={isDark} testID={`${testID}-stage`} />
      </StageRow>
      <SectionRow label={strings.mainScreen} detail={strings.mainScreenNote} isLabelOfControl isMarked={markedId === "display.main"} testID={`${testID}-main`}>
        <Select label={strings.mainScreen} value={screens.mainId} options={screens.screens.map((s) => ({ value: s.id, label: s.name }))} testID={`${testID}-main-select`} onChange={screens.setMain} />
      </SectionRow>
    </Section>
    <Section title={strings.screens} testID={`${testID}-list`}>
      {screens.screens.map((s, i) => {
        const b = screens.boxes[i]!;
        const k = Math.min(52 / b.w, 36 / b.h);
        return (
          <SectionRow key={s.id} label={s.name} detail={s.id === main.id ? strings.isMain : strings.beside(strings.sides[screens.standsOf(s.id).side], screens.standsOf(s.id).beside.name)}
            testID={`${testID}-list-${s.id}`} onPress={() => onShow(s.id)}
            picture={<Thumb role="none"><ScreenPicture w={b.w * k} h={b.h * k} points={b.w} wallpaper={wallpaper} accent={accent} isDark={isDark} hasDock={s.id === main.id} /></Thumb>} />
        );
      })}
    </Section>
    {forAll}
  </>;
};
