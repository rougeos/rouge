import type { FC, ReactNode } from "react";
import {
  Button,
  Column,
  FolderIcon,
  IconButton,
  Row,
  Section,
  SectionRow,
} from "@rouge-kit/components";
import { minusCircle, plus } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { cleaned, isolated } from "@rouge-kit/system";
import { useEnvironmentFolders } from "./useEnvironmentFolders.ts";

//
// Props.
//

interface EnvironmentFoldersProps {
  readonly folders: readonly string[];
  readonly isDisabled: boolean;
  readonly testID: string;
  /** A last row, for what the folders are waiting for. */
  readonly children?: ReactNode;
  readonly onChange: (folders: readonly string[]) => void;
}

//
// Style.
//

const Folders = tiwi(Column)`
  w-full
  gap-fields
`;

const Actions = tiwi(Row)`
  justify-end
  gap-controls
`;

//
// Component.
//

export const EnvironmentFolders: FC<EnvironmentFoldersProps> = (props) => {
  const { folders, isDisabled, testID, children, onChange } = props;
  const { home, places, canChoose, isChoosing, problem, choose } = useEnvironmentFolders(
    folders,
    isDisabled,
    onChange,
  );
  const canRemove = !isDisabled && !isChoosing;

  return (
    <Folders role="none">
      <Section
        title={t`Shared Folders`}
        note={
          problem === "bytes"
            ? t`This folder’s name has characters that can’t be used. Choose another folder.`
            : problem === "failed"
              ? t`The folder picker couldn’t open. Try again.`
              : undefined
        }
        isStatus
        testID={testID}
      >
        {folders.length === 0 && (
          <SectionRow label={t`This environment can’t see your files.`} testID={`${testID}-none`} />
        )}
        {folders.map((folder, index) => {
          const [name, ...above] = folder.split("/").reverse();
          const files = `${home}/files`;
          const parent = above.reverse().join("/");
          // A folder of the person's files needs no more than its name.
          const place =
            parent === files
              ? undefined
              : isolated(
                  cleaned(
                    parent.startsWith(`${files}/`) ? parent.slice(files.length + 1) : parent,
                  ),
                );
          const shown = isolated(cleaned(name ?? folder));
          return (
            <SectionRow
              key={folder}
              label={shown}
              value={place === undefined ? undefined : t`in ${place}`}
              picture={
                <FolderIcon kind={places.find((one) => one.path === folder)?.kind} size={32} />
              }
              testID={`${testID}-${index}`}
            >
              <IconButton
                label={t`Remove ${shown}`}
                icon={minusCircle}
                isDisabled={!canRemove}
                testID={`${testID}-remove-${index}`}
                onPress={() => onChange(folders.filter((item) => item !== folder))}
              />
            </SectionRow>
          );
        })}
        {children}
      </Section>
      <Actions role="none">
        <Button
          icon={plus}
          isDisabled={!canChoose}
          testID={`${testID}-add`}
          onPress={() => choose(t.string`Add a Folder`)}
        >
          <Tr>Add Folder…</Tr>
        </Button>
      </Actions>
    </Folders>
  );
};
