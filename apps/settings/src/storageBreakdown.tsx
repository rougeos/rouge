// This pane belongs to the Storage page in T372. Its parent owns navigation.
import type { FC } from "react";
import { Column, Section, SectionRow } from "@rouge-kit/components";
import { clock, folder, hardDrive, hourglass, user, users } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { StorageApps } from "./storageApps.tsx";
import { StorageCapacity } from "./storageCapacity.tsx";
import { storageCategories } from "./storageCategories.ts";
import { StorageDetails } from "./storageDetails.tsx";
import { StorageFiles } from "./storageFiles.tsx";
import { StorageNotice } from "./storageNotice.tsx";
import { StorageTile } from "./storageTile.tsx";
import { storageSize } from "./storageSize.ts";
import { useStorage } from "./useStorage.ts";

//
// Types.
//

export type StoragePage =
  | { readonly kind: "overview" | "apps" }
  | { readonly kind: "files"; readonly folderId?: string }
  | { readonly kind: "app"; readonly id: string };

//
// Props.
//

interface StorageBreakdownProps {
  readonly page: StoragePage;
  readonly testID: string;
  readonly onOpen: (page: StoragePage) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  gap-4
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const StorageBreakdown: FC<StorageBreakdownProps> = props => {
  const { page, testID, onOpen } = props;
  const { report, isMeasuring, free } = useStorage();
  if (isMeasuring) {
    return (
      <Layout role="none">
        {page.kind === "overview" && <StorageNotice free={free} isMeasuring={isMeasuring} testID={`${testID}-notice`} />}
        <Layout role="status" aria-label={t`Measuring storage…`} testID={`${testID}-measuring`}>
          <Section>
            <SectionRow label={t`Measuring storage…`} detail={t`Checking how much space the system, files and apps use.`}
              picture={<StorageTile icon={hourglass} hue="blue" />} />
          </Section>
        </Layout>
      </Layout>
    );
  }
  if (!report) {
    return <Note role="status"><Tr>Storage information isn’t available right now.</Tr></Note>;
  }
  if (page.kind === "app") {
    const item = report.apps.find(app => app.id === page.id);
    return item ? (
      <Layout role="none">
        <StorageDetails item={item} testID={`${testID}-details`} />
      </Layout>
    ) : <Note role="status"><Tr>This app is no longer listed.</Tr></Note>;
  }

  if (page.kind === "files") {
    const category = report.folders.find(item => item.id === page.folderId);
    if (page.folderId !== undefined && !category) {
      return <Note role="status"><Tr>This folder is no longer listed.</Tr></Note>;
    }
    const files = category ? report.files.filter(item => item.folderId === category.id) : report.files;
    return <StorageFiles files={files} bytes={category?.bytes ?? report.fileBytes} testID={`${testID}-files`} />;
  }

  const { account, apps, fileBytes, others, sharedRuntimes, system, reserve } = report;
  const size = storageSize(fileBytes);
  return (
    <Layout role="none" testID={testID}>
      {page.kind === "overview" && (
        <>
          <StorageNotice free={free} isMeasuring={isMeasuring} testID={`${testID}-notice`} />
          <StorageCapacity report={report} testID={`${testID}-capacity`} />
          <Section title={t`System`} testID={`${testID}-system`}>
            <SectionRow label={t`Operating System`} value={system === undefined ? t`Unknown` : storageSize(system)}
              picture={<StorageTile icon={hardDrive} />} testID={`${testID}-os`} />
            <SectionRow label={t`Reserved Space`} detail={t`For updates and emergencies`}
              value={reserve === undefined ? t`Unknown` : storageSize(reserve)}
              picture={<StorageTile icon={clock} />} testID={`${testID}-reserve`} />
          </Section>
          {others && (
            <Section title={t`People`} testID={`${testID}-people`}>
              <SectionRow label={t`You`} value={storageSize(account.used)} picture={<StorageTile icon={user} hue="green" />}
                testID={`${testID}-you`} />
              {others.accounts ? others.accounts.map(person => (
                <SectionRow key={person.id} label={person.label} value={storageSize(person.bytes)}
                  picture={<StorageTile icon={user} hue="pink" />} testID={`${testID}-person-${person.id}`} />
              )) : (
                <SectionRow label={t`Other People`} value={others.total === undefined ? t`Unknown` : storageSize(others.total)}
                  picture={<StorageTile icon={users} hue="pink" />} testID={`${testID}-others`} />
              )}
            </Section>
          )}
          <Section title={t`Your Files · ${size}`} testID={`${testID}-files`}>
            {storageCategories(report).map(item => (
              <SectionRow key={item.id} label={item.name} value={storageSize(item.bytes)}
                picture={<StorageTile icon={folder} hue={item.tone} />} testID={`${testID}-files-${item.id}`}
                onPress={() => onOpen({ kind: "files", folderId: item.id })} />
            ))}
            <SectionRow label={t`Show All Files`} testID={`${testID}-files-all`} onPress={() => onOpen({ kind: "files" })} />
          </Section>
        </>
      )}
      {(apps.length > 0 || report.programBytes !== undefined || sharedRuntimes !== undefined) && (
        <StorageApps report={report} testID={`${testID}-apps`} onOpen={onOpen} />
      )}
    </Layout>
  );
};
