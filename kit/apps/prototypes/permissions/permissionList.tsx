// What an app asks for: one group, a row and a switch for each permission, the app's reason under it.
import type { FC } from "react";
import { Icon, Section, SectionRow, Switch } from "@rouge-kit/components";
import { bell, camera, folder, mapPin, mic, type Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { AskedPermission } from "./cases.ts";
import type { PermissionStrings, Word } from "./strings.ts";

//
// Constants.
//

const GLYPH: Record<Word, IconData> = { files: folder, camera, microphone: mic, location: mapPin, notifications: bell };

//
// Props.
//

interface PermissionListProps {
  readonly permissions: readonly AskedPermission[];
  readonly allowed: ReadonlySet<Word>;
  readonly text: PermissionStrings;
  readonly testID: string;
  readonly onChange: (word: Word, isAllowed: boolean) => void;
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

export const PermissionList: FC<PermissionListProps> = props => {
  const { permissions, allowed, text, testID, onChange } = props;

  return (
    <Section testID={testID}>
      {permissions.map(({ word, reason }) => (
        <SectionRow key={word} label={text.words[word]} isLabelOfControl
          detail={[reason === undefined ? undefined : text.appSays(reason), word === "files" ? text.filesNote : undefined].filter(Boolean).join("\n") || undefined}
          picture={<Glyph role="none"><Icon icon={GLYPH[word]} size={16} stroke={1.75} /></Glyph>} testID={`${testID}-${word}`}>
          <Switch label={text.words[word]} isChecked={allowed.has(word)} testID={`${testID}-${word}-switch`} onChange={isAllowed => onChange(word, isAllowed)} />
        </SectionRow>
      ))}
    </Section>
  );
};
