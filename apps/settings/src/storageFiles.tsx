// A measured group, with file locations and allocated sizes in descending order.
import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { file, fileArchive, fileVideoCamera, hardDrive } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { storageSize } from "./storageSize.ts";
import { StorageTile } from "./storageTile.tsx";
import type { StorageReport } from "./useStorage.ts";

//
// Props.
//

interface StorageFilesProps {
  readonly files: StorageReport["files"];
  readonly bytes: number;
  readonly testID: string;
}

//
// Component.
//

export const StorageFiles: FC<StorageFilesProps> = props => {
  const { files, bytes, testID } = props;
  const size = storageSize(bytes);
  return (
    <Section title={t`Space on Disk · ${size}`}
      note={t`Folders start in Home. Files can share space, so removing a file may free less than its size on disk.`}
      testID={testID}>
      {files.map(item => {
        const size = storageSize(item.logicalSize);
        const used = storageSize(item.bytes);
        const hasDifferentSizes = item.bytes !== item.logicalSize;
        const icon = item.name.endsWith(".mov") ? fileVideoCamera : item.name.endsWith(".img") ? hardDrive
          : item.name.endsWith(".zip") ? fileArchive : file;
        return (
          <SectionRow key={item.id} label={item.name} detail={hasDifferentSizes ? t`${item.folder} · ${size} file` : item.folder}
            value={hasDifferentSizes ? t`${used} on disk` : used} picture={<StorageTile icon={icon} hue="blue" />}
            testID={`${testID}-${item.id}`} />
        );
      })}
    </Section>
  );
};
