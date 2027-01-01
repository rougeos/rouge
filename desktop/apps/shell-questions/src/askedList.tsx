// What the app asks for: a row and a switch for each permission, the app's own reason under it.
import type { FC } from "react";
import { Icon, Section, SectionRow, Switch } from "@rouge-kit/components";
import { activity, bell, camera, folder, mapPin, mic, userRoundCheck, type Icon as IconData } from "@rouge-kit/icons";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { folderAccessWords, type AskedPermission } from "@rouge-kit/system";
import { quoted } from "@rouge-kit/open-with/plain-text";
import { DRAWN_WORDS } from "./questionFlow.ts";

//
// Constants.
//

const GLYPH: Readonly<Record<string, IconData>> = { files: folder, camera, microphone: mic, reauthentication: userRoundCheck, location: mapPin, notifications: bell, background: activity };

//
// Props.
//

interface AskedListProps {
  readonly permissions: readonly AskedPermission[];
  readonly allowed: ReadonlySet<string>;
  readonly onChange: (word: string, isAllowed: boolean) => void;
}

//
// Style.
//

const Glyph = tiwi.view`
  shrink-0
  text-secondary
`;

//
// Component.
//

export const AskedList: FC<AskedListProps> = props => {
  const { permissions, allowed, onChange } = props;
  // The folders' list is joined as this language joins one.
  useLocale();
  const folders = permissions.find(p => p.word === "files")?.folders;
  // Folders that are not known are said as all of them: never less than a yes may give.
  const { sentence, names } = folderAccessWords(folders === "not-known" ? undefined : folders);
  const words: Readonly<Record<string, Text>> = {
    files: names === undefined ? sentence : `${sentence}\n${names}`,
    camera: t`Record video with the camera`,
    microphone: t`Record sound with the microphone`,
    reauthentication: t`Ask you to confirm it’s you`,
    location: t`Know where you are`,
    notifications: t`Send you notifications`,
    background: t`Keep running when closed`,
  };

  return (
    <Section title={t`App permissions:`} testID="question-list">
      {permissions.filter(p => DRAWN_WORDS.includes(p.word)).map(({ word, reason: given }) => {
        const reason = given === undefined ? undefined : quoted(given);
        return (
          <SectionRow key={word} label={words[word]!} isLabelOfControl
            detail={reason === undefined ? undefined : t.string`“${reason}”`} isDetailClamped
            picture={<Glyph role="none"><Icon icon={GLYPH[word]!} size={16} stroke={1.75} /></Glyph>} testID={`question-${word}`}>
            <Switch label={words[word]!} isChecked={allowed.has(word)} testID={`question-${word}-switch`} onChange={isAllowed => onChange(word, isAllowed)} />
          </SectionRow>
        );
      })}
    </Section>
  );
};
