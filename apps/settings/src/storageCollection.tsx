// T372's grouped rows for both the first few items and the full generated lists.
// T279 tracks the corresponding virtualized group for unbounded live lists.
import type { FC } from "react";
import { appWindow, archive, box, file, fileArchive, fileVideoCamera, hardDrive } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { StoragePage } from "./storageBreakdown.tsx";
import { StorageGroup } from "./storageGroup.tsx";
import { StorageRow, StorageRowLink } from "./storageRow.tsx";
import { storageSize } from "./storageSize.ts";
import type { StorageReport } from "./useStorage.ts";

//
// Constants.
//

const PREVIEW_COUNT = 3;

//
// Props.
//

interface StorageCollectionProps {
  readonly kind: "apps" | "files";
  readonly report: StorageReport;
  readonly isPreview: boolean;
  readonly testID: string;
  readonly onOpen: (page: StoragePage) => void;
}

//
// Component.
//

export const StorageCollection: FC<StorageCollectionProps> = props => {
  const { kind, report, isPreview, testID, onOpen } = props;
  const { apps, files, sharedRuntimes, programEstimate } = report;
  const limit = isPreview ? PREVIEW_COUNT : undefined;

  if (kind === "files") {
    return (
      <StorageGroup title={isPreview ? t`Large Files` : t`Space on Disk`}
        note={isPreview ? undefined : t`Folders start in Home. Files can share space, so removing a file may free less than its size on disk.`}
        testID={testID} onShowAll={isPreview && files.length > PREVIEW_COUNT ? () => onOpen({ kind }) : undefined}>
        {files.slice(0, limit).map((item, i) => {
          const size = storageSize(item.logicalSize);
          const used = storageSize(item.bytes);
          const hasDifferentSizes = item.bytes !== item.logicalSize;
          const icon = item.name.endsWith(".mov") ? fileVideoCamera : item.name.endsWith(".img") ? hardDrive
            : item.name.endsWith(".zip") ? fileArchive : file;
          return (
            <StorageRow key={item.id} title={item.name}
              detail={hasDifferentSizes ? t`${item.folder} · ${size} file` : item.folder}
              value={hasDifferentSizes ? t`${used} on disk` : used} icon={icon} hue="blue"
              isFirst={i === 0} testID={`${testID}-${item.id}`} />
          );
        })}
      </StorageGroup>
    );
  }

  const { appData } = report.account;
  const amount = appData === undefined ? undefined : storageSize(appData);
  const title = !isPreview && amount !== undefined ? t`App Data · ${amount}` : t`App Data`;
  const note = appData === undefined
    ? t`Some measurements are missing. App data is included in Everything Else.`
    : t`Includes saved work, settings, caches and temporary files.`;

  return (
    <>
      {apps.length > 0 && (
        <StorageGroup title={title} note={note}
          testID={testID} onShowAll={isPreview && apps.length > PREVIEW_COUNT ? () => onOpen({ kind }) : undefined}>
          {apps.slice(0, limit).map((app, i) => {
            const size = app.bytes === undefined ? t`Unknown` : storageSize(app.bytes);
            const detail = app.isInstalled ? undefined : t`Removed, data kept`;
            return (
              <StorageRowLink key={app.id} label={detail ? t`${app.name}, ${detail}, ${size}` : t`${app.name}, ${size}`}
                isFirst={i === 0} testID={`${testID}-${app.id}-open`} onOpen={() => onOpen({ kind: "app", id: app.id })}>
                <StorageRow title={app.name} detail={detail} value={size} icon={app.isInstalled ? appWindow : archive}
                  hue={app.isInstalled ? "indigo" : "silver"} isFirst testID={`${testID}-${app.id}`} />
              </StorageRowLink>
            );
          })}
        </StorageGroup>
      )}
      <StorageGroup title={t`Estimated Installation Sizes`}
        note={programEstimate === undefined && sharedRuntimes === undefined ? undefined
          : t`Different versions can share files, so these estimates can exceed the space used on disk.`}
        testID={`${testID}-estimates`}>
        <StorageRow title={t`Programs in Your Account`} icon={appWindow} hue="indigo"
          value={programEstimate === undefined ? t`Unknown` : storageSize(programEstimate)}
          isFirst testID={`${testID}-programs`} />
        <StorageRow title={t`Shared Runtimes and Extensions`} icon={box}
          value={sharedRuntimes === undefined ? t`Unknown` : storageSize(sharedRuntimes)}
          testID={`${testID}-shared`} />
      </StorageGroup>
    </>
  );
};
