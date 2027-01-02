// A stand-in for the system's folder dialog (T2891), and clearly one: a short list of the folders a
// person may give an app. The real page opens the system's own.
import type { FC } from "react";
import { Dialog, FolderIcon, Section, SectionRow } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AskedFolder } from "@rouge-kit/system";
import { folderKind, folderPath, folderTitle } from "./folderNames.ts";

//
// Props.
//

interface AddFolderDialogProps {
  readonly offered: readonly AskedFolder[];
  readonly testID: string;
  readonly onChoose: (folder: AskedFolder) => void;
  readonly onCancel: () => void;
}

//
// Style.
//

// Dialog and Section supply the layout.

//
// Component.
//

export const AddFolderDialog: FC<AddFolderDialogProps> = props => {
  const { offered, testID, onChoose, onCancel } = props;

  return (
    <Dialog title={t`Add a Folder`} description={t`A stand-in for the system’s folder dialog.`} confirmLabel={t`Cancel`} testID={testID} onConfirm={onCancel}>
      <Section>
        {offered.map((folder, index) => (
          <SectionRow key={folder.name} label={folderTitle(folder.name)} detail={folderPath(folder.name)} isAction
            picture={<FolderIcon kind={folderKind(folder.name)} size={32} />} testID={`${testID}-choice-${index}`} onPress={() => onChoose(folder)} />
        ))}
      </Section>
    </Dialog>
  );
};
