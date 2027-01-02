// The Folders section of an app's page (T2891), built as a development environment's is: a row that
// adds a folder, then a row for each folder with its remove button. All folders, where that is held,
// is a row of its own above them. A path is said only where two folders have the same name.
import { useState, type FC } from "react";
import { Button, FolderIcon, IconButton, Section, SectionRow } from "@rouge-kit/components";
import { minusCircle } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { AddFolderDialog } from "./addFolderDialog.tsx";
import { folderKind, folderPath, folderTitle } from "./folderNames.ts";
import { useFolderAccess } from "./useFolderAccess.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface FoldersSectionProps {
  readonly appId: string;
  readonly appName: string;
  readonly testID: string;
}

//
// Style.
//

// Section and SectionRow supply the layout.

//
// Component.
//

export const FoldersSection: FC<FoldersSectionProps> = props => {
  const { appId, appName, testID } = props;
  const { isShown, folders, isAllHeld, canAdd, offered, isForNextStart, onAdd, onRemove, onRemoveAll } = useFolderAccess(appId);
  const [isAdding, setIsAdding] = useState(false);

  if (!isShown) {
    return null;
  }

  return (
    <Section title={t`Folders`} note={isForNextStart ? strings.folderNextStart(appName) : undefined} testID={testID}>
      {canAdd ? (
        <SectionRow label={t`Add a Folder`} isLabelOfControl>
          <Button label={t`Add a Folder`} testID={`${testID}-add`} onPress={() => setIsAdding(true)}><Tr>Add…</Tr></Button>
          {isAdding ? <AddFolderDialog offered={offered} testID={`${testID}-dialog`} onChoose={(folder) => { setIsAdding(false); onAdd(folder); }} onCancel={() => setIsAdding(false)} /> : undefined}
        </SectionRow>
      ) : null}
      {isAllHeld ? (
        <SectionRow label={t`All Folders`} picture={<FolderIcon size={32} />} testID={`${testID}-all`}>
          <IconButton label={t`Remove All Folders`} icon={minusCircle} testID={`${testID}-remove-all`} onPress={onRemoveAll} />
        </SectionRow>
      ) : null}
      {folders.map(({ name, level }, index) => {
        const title = folderTitle(name);
        const isShared = folders.some((other) => other.name !== name && folderTitle(other.name) === title);
        return (
          <SectionRow key={name} label={title} detail={isShared ? folderPath(name) : undefined} value={level === "read" ? t`Read Only` : undefined}
            picture={<FolderIcon kind={folderKind(name)} size={32} />} testID={`${testID}-folder-${index}`}>
            <IconButton label={t`Remove ${title}`} icon={minusCircle} testID={`${testID}-remove-${index}`} onPress={() => onRemove(name)} />
          </SectionRow>
        );
      })}
    </Section>
  );
};
