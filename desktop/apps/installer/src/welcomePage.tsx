// The first page: what the person reads in, types with, and needs to see by. What is not touched is not
// sent: the setup of the installed computer starts from what is chosen here.
// Until then the two lists show what the stick itself runs with, English and its US keyboard.
import type { FC } from "react";
import { Button, Checkbox, Row, Select, Text } from "@rouge-kit/components";
import { t, Tr, type Text as Words } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { InstallAnswers } from "@rouge-kit/system/installer";
import { InstallerPage } from "./installerPage.tsx";

//
// Constants.
//

// Each language by its own name.
const LANGUAGES = [
  { value: "en_US.UTF-8", label: "English" },
  { value: "de_DE.UTF-8", label: "Deutsch" },
  { value: "es_ES.UTF-8", label: "Español" },
  { value: "fr_FR.UTF-8", label: "Français" },
  { value: "it_IT.UTF-8", label: "Italiano" },
  { value: "ko_KR.UTF-8", label: "한국어" },
  { value: "pt_BR.UTF-8", label: "Português (Brasil)" },
  { value: "zh_CN.UTF-8", label: "简体中文" },
];

const keyboards = (): { readonly value: string; readonly label: Words }[] => [
  { value: "us", label: t`English (US)` },
  { value: "gb", label: t`English (UK)` },
  { value: "de", label: t`German` },
  { value: "es", label: t`Spanish` },
  { value: "fr", label: t`French` },
  { value: "it", label: t`Italian` },
  { value: "kr", label: t`Korean` },
  { value: "br", label: t`Portuguese (Brazil)` },
];

//
// Props.
//

interface WelcomePageProps {
  readonly answers: InstallAnswers;
  readonly onAnswer: (answers: InstallAnswers) => void;
  readonly onContinue: () => void;
}

//
// Style.
//

const Field = tiwi(Row)`
  items-center
  gap-3
`;

const Name = tiwi.text`
  w-32
  text-primary
`;

//
// Component.
//

export const WelcomePage: FC<WelcomePageProps> = props => {
  const { answers, onAnswer, onContinue } = props;
  const { accessibility = {} } = answers;
  const see = (one: InstallAnswers["accessibility"]) => onAnswer({ ...answers, accessibility: { ...accessibility, ...one } });

  return (
    <InstallerPage
      testID="installer-welcome"
      title={t`Install Rouge`}
      buttons={<Button isDefault testID="installer-continue" onPress={onContinue}><Tr>Continue</Tr></Button>}
    >
      <Field>
        <Name><Tr>Language</Tr></Name>
        <Select label={t`Language`} options={LANGUAGES} value={answers.language} defaultValue={LANGUAGES[0].value} testID="installer-language" onChange={language => onAnswer({ ...answers, language })} />
      </Field>
      <Field>
        <Name><Tr>Keyboard</Tr></Name>
        <Select label={t`Keyboard`} options={keyboards()} value={answers.keyboard?.layout} defaultValue="us" testID="installer-keyboard" onChange={layout => onAnswer({ ...answers, keyboard: { layout, variant: "" } })} />
      </Field>
      <Checkbox isChecked={!!accessibility.largerText} testID="installer-larger-text" onChange={largerText => see({ largerText })}>{t`Larger text`}</Checkbox>
      <Checkbox isChecked={!!accessibility.moreContrast} testID="installer-more-contrast" onChange={moreContrast => see({ moreContrast })}>{t`More contrast`}</Checkbox>
      <Checkbox isChecked={!!accessibility.lessMotion} testID="installer-less-motion" onChange={lessMotion => see({ lessMotion })}>{t`Less motion`}</Checkbox>
    </InstallerPage>
  );
};
