// Folder access on an app's page (T2891): one row, Your Files, whose pop-up holds the answer in a
// word or two. One or two folders are named in it; three or more are counted, and their names stand
// under the choices. All Folders is there only for an app that was allowed them all before.
import type { FC } from "react";
import { SectionRow, Select } from "@rouge-kit/components";
import { isEveryFolder, type AskedFolder } from "@rouge-kit/system";
import type { FolderChoice } from "./useFolderAccess.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const NAMES: Readonly<Record<string, string>> = {
  "xdg-documents": "Documents", "xdg-download": "Downloads", "xdg-pictures": "Pictures", "~/files/Projects": "Projects",
};

//
// Props.
//

interface FilesRowProps {
  readonly asks: readonly AskedFolder[];
  readonly choice: FolderChoice;
  readonly isAllHeld: boolean;
  readonly isMarked: boolean;
  readonly testID: string;
  readonly onChange: (choice: FolderChoice) => void;
}

//
// Component.
//

const nameOf = ({ name, level }: AskedFolder) => {
  const folder = NAMES[name] ?? name;
  return level === "read" ? strings.readOnly(folder) : folder;
};

export const FilesRow: FC<FilesRowProps> = props => {
  const { asks, choice, isAllHeld, isMarked, testID, onChange } = props;
  const isEvery = isEveryFolder(asks);
  const isCounted = !isEvery && asks.length > 2;
  const asked = isEvery ? strings.allFolders : isCounted ? strings.folderCount(asks.length) : asks.map(nameOf).join(", ");

  return (
    <SectionRow label={strings.yourFiles} isLabelOfControl isMarked={isMarked} testID={testID}>
      <Select label={strings.yourFiles} value={choice} testID={`${testID}-select`} onChange={(v) => onChange(v as FolderChoice)}
        options={[
          ...(isAllHeld && !isEvery ? [{ value: "all", label: strings.allFolders }] : []),
          { value: "asked", label: asked },
          { value: "off", label: strings.off },
          ...(isCounted ? [{ separator: true } as const, ...asks.map((folder) => ({ group: nameOf(folder) }))] : []),
        ]} />
    </SectionRow>
  );
};
