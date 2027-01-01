import type { FC, ReactNode } from "react";
import { Button, FolderIcon, IconButton, Section, SectionRow } from "@rouge-kit/components";
import { minusCircle } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { cleaned, isolated } from "@rouge-kit/system";
import { useEnvironmentFolders } from "./useEnvironmentFolders.ts";

//
// Props.
//

interface EnvironmentFoldersProps {
  readonly folders: readonly string[];
  readonly isCreating: boolean;
  readonly isDisabled: boolean;
  readonly testID: string;
  /** A row over the folders, about them. */
  readonly children?: ReactNode;
  readonly onChange: (folders: readonly string[]) => void;
}

//
// Style.
//

// Section and SectionRow supply the layout in both places.

//
// Component.
//

export const EnvironmentFolders: FC<EnvironmentFoldersProps> = (props) => {
  const { folders, isCreating, isDisabled, testID, children, onChange } = props;
  const { home, places, canChoose, isChoosing, problem, choose } = useEnvironmentFolders(
    folders,
    isDisabled,
    onChange,
  );
  const canRemove = !isDisabled && !isChoosing && (isCreating || folders.length > 1);

  return (
    <Section
      title={t`Folders`}
      note={
        isCreating && folders.length === 0
          ? t`Choose at least one folder for this environment.`
          : isCreating
            ? t`Programs in this environment can read and change files in these folders.`
            : t`Programs can read and change files in these folders. Linked apps see changes after you reopen them.`
      }
      testID={testID}
    >
      {children}
      <SectionRow
        label={t`Add a Folder`}
        detail={
          problem === "bytes"
            ? t`This folder’s name or path contains characters the environment can’t use. Choose another folder.`
            : problem === "failed"
              ? t`The folder picker couldn’t open. Try again.`
              : undefined
        }
        isWarning={problem !== undefined}
        isStatus={problem !== undefined}
      >
        <Button
          label={t`Add a Folder`}
          isDisabled={!canChoose}
          testID={`${testID}-add`}
          onPress={() => choose(t.string`Add a Folder`)}
        >
          <Tr>Add…</Tr>
        </Button>
      </SectionRow>
      {folders.map((folder, index) => {
        const name = isolated(cleaned(folder.slice(folder.lastIndexOf("/") + 1)));
        const path = isolated(
          cleaned(folder.startsWith(`${home}/`) ? `~${folder.slice(home.length)}` : folder),
        );
        return (
          <SectionRow
            key={folder}
            label={name}
            value={path}
            picture={
              <FolderIcon kind={places.find((place) => place.path === folder)?.kind} size={32} />
            }
          >
            <IconButton
              label={t`Remove ${path}`}
              icon={minusCircle}
              isDisabled={!canRemove}
              testID={`${testID}-remove-${index}`}
              onPress={() => onChange(folders.filter((item) => item !== folder))}
            />
          </SectionRow>
        );
      })}
    </Section>
  );
};
