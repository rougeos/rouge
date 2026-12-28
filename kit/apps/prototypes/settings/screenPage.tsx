// The Screen page (T372; the owner, 2026-12-28: "I need to see what the arrangement editing will look
// like, what multi-display settings will look like. The size setting is a little bland, let's also take
// inspiration from Apple. Give me multiple options."), in the three ways of screen-view.ts. With one
// screen there is nothing to arrange, and all three are that screen's settings on one page.
import { useContext, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Dialog, Section, SectionRow, Select } from "@rouge-kit/components";
import { placedOf } from "./catalog.ts";
import { ScreenPicture } from "./screenPicture.tsx";
import { ScreenRows } from "./screenRows.tsx";
import { ScreenStage } from "./screenStage.tsx";
import { ScreenViewContext } from "./screen-view.ts";
import { SettingRow } from "./settingRow.tsx";
import { strings } from "./strings.ts";
import { RowWidthContext } from "./useRowWidth.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { ScreensContext } from "./useScreens.ts";

//
// Constants.
//

const DIALOG_WIDTH = 472;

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
  const { look, shownId, onShow } = useContext(ScreenViewContext);
  const [isArranging, setIsArranging] = useState(false);
  const hasSeveral = screens.screens.length > 1;
  const shown = screens.screens.find((s) => s.id === shownId);
  const first = shown ?? screens.screens[0]!;
  const hasBarsEverywhere = values.get("display.bars") !== "On the Main Screen";

  const setting = (id: string) => (
    <SettingRow key={id} setting={placedOf(id).setting} values={values} isMarked={markedId === id} testID={`${testID}-${id}`} onChange={onChange} onOpenApp={() => {}} />
  );
  const rowsOf = (screen: typeof first) => (
    <ScreenRows screen={screen} screens={screens} look={look} wallpaper={wallpaper} accent={accent} isDark={isDark} values={values} markedId={markedId} testID={`${testID}-${screen.id}`} onChange={onChange} />
  );
  const stage = (height: number, canShow: boolean) => (
    <ScreenStage screens={screens} shownId={canShow ? first.id : undefined} height={height} wallpaper={wallpaper} accent={accent} isDark={isDark} hasBarsEverywhere={hasBarsEverywhere}
      testID={`${testID}-stage`} onShow={canShow ? onShow : undefined} />
  );
  const forAll = (
    <Section title={hasSeveral && look !== "tabs" ? strings.allScreens : undefined} testID={`${testID}-all`}>
      {setting("appearance.textSize")}
      {setting("display.night")}
      {values.get("display.night") === true && setting("display.nightSchedule")}
    </Section>
  );
  const mainRow = (
    <SectionRow label={strings.mainScreen} detail={strings.mainScreenNote} isLabelOfControl isMarked={markedId === "display.main"} testID={`${testID}-main`}>
      <Select label={strings.mainScreen} value={screens.mainId} options={screens.screens.map((s) => ({ value: s.id, label: s.name }))} testID={`${testID}-main-select`} onChange={screens.setMain} />
    </SectionRow>
  );

  if (!hasSeveral) {
    return <>
      <Section testID={`${testID}-one`}>{rowsOf(first)}</Section>
      {forAll}
    </>;
  }
  if (look === "list") {
    return shown != null ? <Section testID={`${testID}-one`}>{rowsOf(shown)}</Section> : <>
      <Section title={strings.screens} testID={`${testID}-list`}>
        {screens.screens.map((s, i) => {
          const b = screens.boxes[i]!;
          const k = Math.min(52 / b.w, 36 / b.h);
          return (
            <SectionRow key={s.id} label={s.name} detail={s.id === screens.mainId ? strings.isMain : strings.besideMain(strings.sides[screens.sideOfMain(s.id)], screens.screens.find((m) => m.id === screens.mainId)!.name)}
              value={s.step === s.defaultStep ? strings.sizeDefault : strings.sizeWords[s.step - s.defaultStep + 2]} testID={`${testID}-list-${s.id}`} onPress={() => onShow(s.id)}
              picture={<Thumb role="none"><ScreenPicture w={b.w * k} h={b.h * k} points={b.w} wallpaper={wallpaper} accent={accent} isDark={isDark} hasBars={false} /></Thumb>} />
          );
        })}
        <SectionRow label={strings.arrangement} isMarked={markedId === "display.arrangement"} testID={`${testID}-arrangement`}>
          <Button testID={`${testID}-arrange`} onPress={() => setIsArranging(true)}>{strings.arrange}</Button>
          {isArranging ? (
            <Dialog title={strings.arrangeTitle} description={strings.arrangementNote} confirmLabel={strings.arrangeDone} isWide testID={`${testID}-dialog`} onConfirm={() => setIsArranging(false)}>
              <RowWidthContext.Provider value={DIALOG_WIDTH}>{stage(260, false)}</RowWidthContext.Provider>
            </Dialog>
          ) : null}
        </SectionRow>
        {mainRow}
        {setting("display.bars")}
      </Section>
      {forAll}
    </>;
  }
  if (look === "tabs" && shown != null) {
    return <Section testID={`${testID}-one`}>{rowsOf(shown)}</Section>;
  }
  return <>
    <Section title={look === "page" ? strings.arrangement : undefined} note={strings.arrangementNote} testID={`${testID}-arrangement`}>
      <StageRow role="none">{stage(look === "page" ? 220 : 280, look === "page")}</StageRow>
      {mainRow}
      {setting("display.bars")}
    </Section>
    {look === "page" ? (
      <Section testID={`${testID}-one`}>
        <SectionRow label={strings.settingsFor} isLabelOfControl testID={`${testID}-for`}>
          <Select label={strings.settingsFor} value={first.id} options={screens.screens.map((s) => ({ value: s.id, label: s.name }))} testID={`${testID}-for-select`} onChange={onShow} />
        </SectionRow>
        {rowsOf(first)}
      </Section>
    ) : null}
    {forAll}
  </>;
};
