// What the app asks for: a row and a switch for each permission, and a row for each folder where only
// some are asked for, the app's own reason under the first. Where the system keeps an answer for each
// folder, each folder's row has its switch; else the first has the one switch for them all
// (folderChoice.ts).
import type { FC } from "react";
import { Icon, Section, SectionRow, Switch } from "@rouge-kit/components";
import { activity, bell, camera, folder, mapPin, mic, userRoundCheck, type Icon as IconData } from "@rouge-kit/icons";
import { t, useLocale, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { folderAccessWords, folderRowWords, type AskedPermission } from "@rouge-kit/system";
import { quoted } from "@rouge-kit/open-with/plain-text";
import { folderWord, isChosenByFolder, rowFolders } from "./folderChoice.ts";
import { DRAWN_WORDS } from "./questionFlow.ts";

//
// Types.
//

interface AskedRow {
  /** What its switch turns in what is allowed. */
  readonly word: string;
  readonly id: string;
  readonly label: Text;
  readonly icon: IconData;
  readonly detail: string | undefined;
  readonly isFolder: boolean;
  /** The name of its switch. Undefined: it has none. */
  readonly switchLabel: Text | undefined;
}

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
  const files = permissions.find(p => p.word === "files");
  const folders = files?.folders;
  const separate = rowFolders(folders);
  const isByFolder = isChosenByFolder(files);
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
  const rows = permissions.filter(p => DRAWN_WORDS.includes(p.word)).flatMap(({ word, reason: given }): AskedRow[] => {
    const said = given === undefined ? undefined : quoted(given);
    const reason = said === undefined ? undefined : t.string`“${said}”`;
    if (word !== "files" || separate === undefined) {
      const label = words[word]!;
      return [{ word, id: word, label, icon: GLYPH[word]!, detail: reason, isFolder: false, switchLabel: label }];
    }
    return separate.map((folder, index) => {
      // The app's reason is about its files: it is said once, under the first.
      const label = folderRowWords(folder);
      // The one switch for all of them is named by the sentence that says them all.
      const switchLabel = isByFolder ? label : index === 0 ? allFoldersText(separate) : undefined;
      return { word: isByFolder ? folderWord(folder.name) : "files", id: `folder-${index}`, label, icon: GLYPH.files!, detail: index === 0 ? reason : undefined, isFolder: true, switchLabel };
    });
  });

  return (
    <Section title={t`App permissions:`} testID="question-list">
      {rows.map(({ word, id, label, icon, detail, isFolder, switchLabel }) => (
        <SectionRow key={id} label={label} isLabelOfControl={switchLabel !== undefined && String(switchLabel) === String(label)} isLabelClamped={isFolder} detail={detail} isDetailClamped
          picture={<Glyph role="none"><Icon icon={icon} size={16} stroke={1.75} /></Glyph>} testID={`question-${id}`}>
          {switchLabel === undefined ? undefined : <Switch label={switchLabel} isChecked={allowed.has(word)} testID={`question-${id}-switch`} onChange={isAllowed => onChange(word, isAllowed)} />}
        </SectionRow>
      ))}
    </Section>
  );
};
