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
  const { apps, files, sharedRuntimes, appTotals } = report;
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

  const { reclaimableCache } = report.account;
  const cache = reclaimableCache ? storageSize(reclaimableCache) : undefined;
  const summary = !isPreview && appTotals ? {
    programs: storageSize(appTotals.programs),
    data: storageSize(appTotals.data),
    total: storageSize(appTotals.total),
  } : undefined;
  const note = summary ? (cache ? t`Clearing app caches could free about ${cache}.` : undefined)
    : cache ? t`App sizes are estimates. Clearing caches could free about ${cache}.` : t`App sizes are estimates.`;

  return (
    <>
      {summary && (
        <StorageGroup title={t`Estimated Space on Disk`}
          note={t`Versions can share files, so removing an app may free less than its estimated size.`}
          testID={`${testID}-summary`}>
          <StorageRow title={t`Apps and Their Data`} detail={t`${summary.programs} in apps and ${summary.data} in your account`}
            value={summary.total} isFirst testID={`${testID}-total`} />
          {sharedRuntimes !== undefined && (
            <StorageRow title={t`Shared by Your Apps`} detail={t`Shown separately from individual app sizes`}
              value={storageSize(sharedRuntimes)} testID={`${testID}-shared`} />
          )}
        </StorageGroup>
      )}
      <StorageGroup title={isPreview ? t`Apps` : t`All Apps`} note={note}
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
        {!summary && sharedRuntimes !== undefined && (
          <StorageRow title={t`Shared by Your Apps`} detail={t`Shown separately from individual app sizes`}
            value={storageSize(sharedRuntimes)} icon={box} isFirst={apps.length === 0} testID={`${testID}-shared`} />
        )}
      </StorageGroup>
    </>
  );
};
