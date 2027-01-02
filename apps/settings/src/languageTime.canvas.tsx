// The Language and Time pages of Settings over made-up data (T3220), with only their controllers
// faked. A canvas entry cannot hold the app's own Window, so each page stands in a frame.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview, SegmentedControl, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import type { ComputerKeyboard } from "@rouge-kit/system";
import { LocaleDialog } from "./localeDialog.tsx";
import { LanguagePage, type LanguagePageProps } from "./languagePage.tsx";
import { useImageLocales } from "./useImageLocales.ts";
import { useKeyboard } from "./useKeyboard.ts";
import { useKeyboardLayouts } from "./useKeyboardLayouts.ts";
import { useLanguageSettings, type LanguageSettingsController } from "./useLanguageSettings.ts";
import { SettingsPage } from "./settingsPage.tsx";
import { TimePage } from "./timePage.tsx";
import { useTime } from "./useTime.ts";

//
// Constants.
//

const GROUP = "Apps/Settings";
const LOCALES = ["de_CH.UTF-8", "de_DE.UTF-8", "en_GB.UTF-8", "en_US.UTF-8", "es_ES.UTF-8", "fr_CH.UTF-8", "fr_FR.UTF-8",
  "hi_IN.UTF-8", "it_IT.UTF-8", "ja_JP.UTF-8", "ko_KR.UTF-8", "pt_BR.UTF-8", "sr_RS.UTF-8@latin", "zh_CN.UTF-8"];
const GERMAN: ComputerKeyboard = { layout: "ch", variant: "" };

const nothing = () => {};

const LANGUAGE: LanguageSettingsController = {
  status: "ready", revision: 1, language: "en_US.UTF-8", moreLanguages: ["ko_KR.UTF-8", "de_CH.UTF-8"], formats: undefined,
  computerLanguage: "en_US.UTF-8", isLanguageWaiting: false, isMoreWaiting: false, isFormatsWaiting: false, canChange: true,
  isPending: false, unsaved: undefined, onSave: nothing, onDiscard: nothing,
};

const fakes = (language: LanguageSettingsController): readonly Fake[] => [
  fake(useLanguageSettings, () => language),
  fake(useImageLocales, () => ({ status: "listed", locales: LOCALES })),
  fake(useKeyboard, () => ({
    value: { kind: "value", value: { methods: [{ typing: "korean" }], isForgettingWords: false, shortcutKey: undefined } },
    refusal: undefined, forgetRefusal: undefined, forgetting: "none", hasFirst: false, changes: undefined,
    onCancelForget: nothing, onConfirmForget: undefined,
  })),
  fake(useKeyboardLayouts, () => ({
    own: GERMAN, layouts: [{ ...GERMAN, name: "Swiss German", englishName: "German (Switzerland)" }],
    available: [{ layout: "us", variant: "", name: "English (US)", englishName: "English (US)" }],
  })),
  fake(useTime, () => ({ now: new Date("2026-01-15T09:30:00Z"), zone: "Europe/Paris", status: "known" })),
];

//
// Component.
//

const Example: FC<{ readonly page: "language" | "time"; readonly language: LanguageSettingsController; readonly width: number; readonly height: number }> = props => {
  const { page, language, width, height } = props;

  return (
    <Fakes fakes={fakes(language)}>
      <WindowFrame title="Language & Time" width={width} height={height}>
        <SettingsPage pageKey={page} topKey={undefined} label="Language & Time"
          tabs={<SegmentedControl label="Parts of Language & Time" value={page} onChange={nothing}
            options={[{ value: "language", label: "Language" }, { value: "time", label: "Time" }]} />}>
          {page === "language" ? <LanguagePage {...{} as LanguagePageProps} /> : <TimePage />}
        </SettingsPage>
      </WindowFrame>
    </Fakes>
  );
};

const screen = (title: string, page: "language" | "time", height: number, width = 780, language = LANGUAGE) =>
  entry(`Settings: ${title}`, () => <Example page={page} language={language} width={width} height={height} />,
    { group: GROUP, size: [width, height], padding: 0 });

export const Language = screen("Language", "language", 680);
export const LanguageWhole = screen("Language, whole page", "language", 1240);
export const LanguageNarrow = screen("Language, narrow", "language", 1240, 520);
export const LanguageWaiting = screen("Language waiting and not saved", "language", 900, 780, {
  ...LANGUAGE, language: "de_DE.UTF-8", moreLanguages: [], formats: "de_DE.UTF-8", isLanguageWaiting: true,
  isFormatsWaiting: true, unsaved: { choice: { formats: "fr_CH.UTF-8" }, reason: "changed" },
});
export const LanguageUnknown = screen("Language not read", "language", 680, 780, { ...LANGUAGE, status: "unknown" });
export const Time = screen("Time", "time", 680);
export const TimeNarrow = screen("Time, narrow", "time", 480, 520);
export const Choosing = entry("Settings: choosing a language", () => (
  <Preview>
    <LocaleDialog title="Choose Your Language" confirmLabel="Choose" testID="choosing"
      first={{ value: "computer", title: "The Computer’s Language", accessory: "English (United States)" }}
      locales={LOCALES} defaultValue="de_CH.UTF-8" onCancel={nothing} onChoose={nothing} />
  </Preview>
), { group: GROUP, size: [720, 560] });
