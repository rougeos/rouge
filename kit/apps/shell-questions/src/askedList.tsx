// What the app asks for: a row and a switch for each permission, the app's own reason under it.
import type { FC } from "react";
import { Icon, Section, SectionRow, Switch } from "@rouge-kit/components";
import { activity, bell, camera, folder, mapPin, mic, type Icon as IconData } from "@rouge-kit/icons";
import { t, type Msg } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { AskedPermission } from "@rouge-kit/system";
import { DRAWN_WORDS } from "./questionFlow.ts";

//
// Constants.
//

const GLYPH: Readonly<Record<string, IconData>> = { files: folder, camera, microphone: mic, location: mapPin, notifications: bell, background: activity };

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
  const words: Readonly<Record<string, Msg>> = {
    files: t`See and change your Documents, Downloads and other folders`,
    camera: t`Record video with the camera`,
    microphone: t`Record sound with the microphone`,
    location: t`Know where you are`,
    notifications: t`Send you notifications`,
    background: t`Keep running when closed`,
  };

  // What a yes to files does not give (os/docs/flatpak-ceiling.md).
  const notes: Readonly<Record<string, string>> = { files: t.string`Not what other apps keep for themselves` };

  return (
    <Section testID="question-list">
      {permissions.filter(p => DRAWN_WORDS.includes(p.word)).map(({ word, reason }) => (
        <SectionRow key={word} label={words[word]!} isLabelOfControl
          detail={[reason === undefined ? undefined : t.string`“${reason}”`, notes[word]].filter(Boolean).join("\n") || undefined}
          picture={<Glyph role="none"><Icon icon={GLYPH[word]!} size={16} stroke={1.75} /></Glyph>} testID={`question-${word}`}>
          <Switch label={words[word]!} isChecked={allowed.has(word)} testID={`question-${word}-switch`} onChange={isAllowed => onChange(word, isAllowed)} />
        </SectionRow>
      ))}
    </Section>
  );
};
