import type { FC } from "react";
import { Section, SectionRow, Select } from "@rouge-kit/components";
import { keyboard } from "@rouge-kit/icons";
import { languageTag, t, Tr, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { ComputerKeyboard, KeyboardLayout } from "@rouge-kit/system";
import { LANGUAGES, sameKeyboard, type ComputerAnswers, type SaveFailure } from "./computerAnswers.ts";
import { SetupPanel } from "./setupPanel.tsx";

//
// Props.
//

interface SetupLanguageProps {
  readonly value: ComputerAnswers | undefined;
  readonly layouts: readonly KeyboardLayout[];
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly isSaving: boolean;
  readonly failure: SaveFailure | undefined;
  readonly onChange: (edit: Partial<ComputerAnswers>) => void;
  readonly onBack: () => void;
  readonly onSave: ((answers: ComputerAnswers) => void) | undefined;
}

//
// Style.
//

const Notice = tiwi.text`
  text-base
  text-primary
  text-center
  whitespace-normal
`;

//
// Component.
//

// Show each language in its own words. Preserve a saved regional choice too.
function languageOption(value: string) {
  const tag = value.split(".")[0].replace("_", "-");
  try {
    const names = new Intl.DisplayNames([tag], { type: "language" });
    const label = names.of(LANGUAGES.some(one => one.value === value) && !tag.startsWith("pt-") && !tag.startsWith("zh-")
      ? new Intl.Locale(tag).language : tag);
    return { value, label: label ?? value };
  } catch {
    return { value, label: value };
  }
}

const layoutId = (one: ComputerKeyboard) => `${one.layout}:${one.variant}`;

export const SetupLanguage: FC<SetupLanguageProps> = props => {
  const { value, layouts, isLarge, isStrong, isSaving, failure, onChange, onBack, onSave } = props;
  const locale = useLocale();
  const languages = LANGUAGES.map(one => languageOption(one.value));
  if (value && !languages.some(one => one.value === value.language)) {
    languages.unshift(languageOption(value.language));
  }
  const keyboards = layouts.map(one => ({ value: layoutId(one), label: one.name }));
  if (value && !layouts.some(one => sameKeyboard(one, value.keyboard))) {
    // The service may provide a list. Leave the whole answer intact unless edited.
    const { layout, variant } = value.keyboard;
    const variants = variant.split(",");
    const names = layout.split(",").map((code, index) =>
      layouts.find(one => one.layout === code && one.variant === (variants[index] ?? ""))?.name ?? code);
    keyboards.unshift({ value: layoutId(value.keyboard), label: new Intl.ListFormat(languageTag(locale.language)).format(names) });
  }
  const isUnavailable = failure === "unavailable" || (!!value && !onSave);
  const save = () => {
    if (value && !isSaving && onSave) {
      onSave(value);
    }
  };

  return (
    <SetupPanel
      page="language"
      icon={keyboard}
      title={t`Language and keyboard`}
      description={t`Check the suggested keyboard for your language. You can change both later in Settings.`}
      isLarge={isLarge}
      isStrong={isStrong}
      isBusy={isSaving}
      action={isSaving ? t`Saving…` : undefined}
      onBack={onBack}
      onContinue={value && onSave ? save : undefined}
    >
      {value ? (
        <Section>
          <SectionRow label={t`Language`} isLabelOfControl>
            <Select label={t`Language`} options={languages} value={value.language} size="large" width={216}
              isDisabled={isSaving} testID="setup-language" onChange={language => onChange({ language })} />
          </SectionRow>
          <SectionRow label={t`Keyboard`} isLabelOfControl>
            <Select label={t`Keyboard`} options={keyboards} value={layoutId(value.keyboard)} size="large" width={216}
              isDisabled={isSaving} testID="setup-layout" onChange={id => {
                const choice = layouts.find(one => layoutId(one) === id);
                if (choice) {
                  onChange({ keyboard: { layout: choice.layout, variant: choice.variant } });
                }
              }} />
          </SectionRow>
        </Section>
      ) : isUnavailable ? undefined : (
        <Notice role="status"><Tr>Waiting for the computer’s language and keyboard settings…</Tr></Notice>
      )}
      {isUnavailable || (failure && value) ? (
        <Notice role="alert" testID="setup-language-error">
          {isUnavailable ? <Tr>These settings are unavailable. Try again in a moment.</Tr>
            : failure === "notKept" ? <Tr>The computer couldn’t save both choices. Try again.</Tr>
            : failure === "refused" ? <Tr>The computer refused a change. Check your choices and try again.</Tr>
            : <Tr>Check your choices and continue again to confirm they were saved.</Tr>}
        </Notice>
      ) : undefined}
    </SetupPanel>
  );
};
