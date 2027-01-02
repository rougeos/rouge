// What the app asks for: a row and a switch for each permission, and for each folder where only some
// are asked for, the app's own reason under it.
import type { FC } from "react";
import { Icon, Section, SectionRow, Switch } from "@rouge-kit/components";
import { activity, bell, camera, folder, mapPin, mic, userRoundCheck, type Icon as IconData } from "@rouge-kit/icons";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { folderAccessWords, folderRowWords, isEveryFolder, type AskedPermission } from "@rouge-kit/system";
import { quoted } from "@rouge-kit/open-with/plain-text";
import { DRAWN_WORDS, folderWord } from "./questionFlow.ts";

//
// Constants.
//

const GLYPH: Readonly<Record<string, IconData>> = { files: folder, camera, microphone: mic, reauthentication: userRoundCheck, location: mapPin, notifications: bell, background: activity };

const allFoldersText = (folders: Parameters<typeof folderAccessWords>[0]): string => {
  const { sentence, names } = folderAccessWords(folders);
  return names === undefined ? String(sentence) : `${sentence}\n${names}`;
};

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
  // Each folder has its row. All of them, or folders that are not known, are one: never less than a
  // yes may give.
  const separate = folders === undefined || folders === "not-known" || isEveryFolder(folders) ? undefined : folders;
  const words: Readonly<Record<string, Text>> = {
    // (With four folders or more, some only seen, the sentence about all of them has a second part.)
    files: separate === undefined ? allFoldersText(folders === "not-known" ? undefined : folders) : "",
    camera: t`Record video with the camera`,
    microphone: t`Record sound with the microphone`,
    reauthentication: t`Ask you to confirm it’s you`,
    location: t`Know where you are`,
    notifications: t`Send you notifications`,
    background: t`Keep running when closed`,
  };
  const made = t.string`This folder will be created`;
  const rows = permissions.filter(p => DRAWN_WORDS.includes(p.word)).flatMap(({ word, reason: given }) => {
    const said = given === undefined ? undefined : quoted(given);
    const reason = said === undefined ? undefined : t.string`“${said}”`;
    if (word !== "files" || separate === undefined) {
      return [{ word, id: word, label: words[word]!, icon: GLYPH[word]!, detail: reason }];
    }
    return separate.map((folder, index) => {
      const own = folderWord(folder.name);
      // The app's reason is about its files: it is said once, under the first.
      const lines = [index === 0 ? reason : undefined, folder.willBeMade && allowed.has(own) ? made : undefined].filter(line => line !== undefined);
      return { word: own, id: `folder-${index}`, label: folderRowWords(folder), icon: GLYPH.files!, detail: lines.length ? lines.join("\n") : undefined };
    });
  });

  return (
    <Section title={t`App permissions:`} testID="question-list">
      {rows.map(({ word, id, label, icon, detail }) => (
        <SectionRow key={word} label={label} isLabelOfControl detail={detail} isDetailClamped
          picture={<Glyph role="none"><Icon icon={icon} size={16} stroke={1.75} /></Glyph>} testID={`question-${id}`}>
          <Switch label={label} isChecked={allowed.has(word)} testID={`question-${id}-switch`} onChange={isAllowed => onChange(word, isAllowed)} />
        </SectionRow>
      ))}
    </Section>
  );
};
