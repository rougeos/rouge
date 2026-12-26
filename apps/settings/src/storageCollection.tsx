// Bounded sample lists. T279 tracks virtualized groups for long collections.
import type { FC } from "react";
import { Section, SectionRow } from "@rouge-kit/components";
import { appWindow, archive, box, file, fileArchive, fileVideoCamera, hardDrive } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { StoragePage } from "./storageBreakdown.tsx";
import { StorageChart } from "./storageChart.tsx";
import { storageEstimate, storageSize } from "./storageSize.ts";
import { StorageTile } from "./storageTile.tsx";
import type { StorageReport } from "./useStorage.ts";

//
// Constants.
//

const PREVIEW_COUNT = 3;
const FOLDER_TONES = ["blue", "indigo", "green", "gold"] as const;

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
  const { account, apps, files, folders, fileBytes, sharedRuntimes, programEstimate } = report;

  if (kind === "files") {
    const size = storageSize(fileBytes);
    if (isPreview) {
      const parts = folders.map((folder, i) => ({ label: folder.name, bytes: folder.bytes, tone: FOLDER_TONES[i]! }));
      return (
        <Section title={t`Files · ${size}`} testID={testID}>
          <SectionRow label={t`Space by folder`} isWide>
            <StorageChart parts={parts} total={fileBytes} />
          </SectionRow>
          <SectionRow label={t`Show All`} spokenLabel={t`Show All Files`} testID={`${testID}-all`} onPress={() => onOpen({ kind })} />
        </Section>
      );
    }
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
  }

  const data = account.appData === undefined ? undefined : storageSize(account.appData);
  const programs = programEstimate === undefined ? undefined : storageSize(programEstimate);
  const shared = sharedRuntimes === undefined ? undefined : storageSize(sharedRuntimes);
  const total = sharedRuntimes === undefined ? undefined : storageEstimate(account.appData, programEstimate, sharedRuntimes);
  const note = data === undefined || programs === undefined || shared === undefined
    ? t`Some measurements are missing. Open an app to see the available figures.`
    : t`Only ${data} of data counts toward your account. The estimate also includes ${programs} for programs and ${shared} for shared runtimes.`;

  return (
    <Section title={total === undefined ? t`Apps · Unknown` : t`Apps · About ${total}`} note={note} testID={testID}>
      {apps.slice(0, isPreview ? PREVIEW_COUNT : undefined).map(app => {
        const amount = app.isInstalled ? storageEstimate(app.bytes, app.program) : undefined;
        const value = app.isInstalled
          ? amount === undefined ? t`Unknown` : t`About ${amount}`
          : app.retained === undefined ? t`Unknown` : storageSize(app.retained);
        return (
          <SectionRow key={app.id} label={app.name} detail={app.isInstalled ? undefined : t`Removed, data kept`} value={value}
            picture={<StorageTile icon={app.isInstalled ? appWindow : archive} hue={app.isInstalled ? "indigo" : "silver"} />}
            testID={`${testID}-${app.id}`} onPress={() => onOpen({ kind: "app", id: app.id })} />
        );
      })}
      {!isPreview && (
        <SectionRow label={t`Shared Runtimes and Extensions`} picture={<StorageTile icon={box} />}
          value={shared === undefined ? t`Unknown` : t`About ${shared}`}
          testID={`${testID}-shared`} />
      )}
      {isPreview && (
        <SectionRow label={t`Show All`} spokenLabel={t`Show All Apps`} testID={`${testID}-all`} onPress={() => onOpen({ kind })} />
      )}
    </Section>
  );
};
