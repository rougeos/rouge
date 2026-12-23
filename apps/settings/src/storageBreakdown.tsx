// This pane belongs to the Storage page in T372. Its parent owns navigation.
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { clock, hardDrive, user, users } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { StorageCapacity } from "./storageCapacity.tsx";
import { StorageCollection } from "./storageCollection.tsx";
import { StorageDetails } from "./storageDetails.tsx";
import { StorageGroup } from "./storageGroup.tsx";
import { StorageRow } from "./storageRow.tsx";
import { storageSize } from "./storageSize.ts";
import { useStorage } from "./useStorage.ts";

//
// Types.
//

export type StoragePage =
  | { readonly kind: "overview" | "apps" | "files" }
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
  const { report } = useStorage();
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

  const { account, apps, files, others, sharedRuntimes, system, reserve } = report;
  const isOverview = page.kind === "overview";
  return (
    <Layout role="none" testID={testID}>
      {isOverview && <StorageCapacity report={report} testID={`${testID}-capacity`} />}
      {page.kind !== "files" && (apps.length > 0 || report.programEstimate !== undefined || sharedRuntimes !== undefined) && (
        <StorageCollection kind="apps" report={report} isPreview={isOverview} testID={`${testID}-apps`} onOpen={onOpen} />
      )}
      {page.kind !== "apps" && files.length > 0 && (
        <StorageCollection kind="files" report={report} isPreview={isOverview} testID={`${testID}-files`} onOpen={onOpen} />
      )}
      {isOverview && others && (
        <StorageGroup title={t`People`} testID={`${testID}-people`}>
          <StorageRow title={t`You`} detail={t`Your files and app data`} value={storageSize(account.used)}
            icon={user} hue="green" isFirst testID={`${testID}-you`} />
          {others.accounts ? others.accounts.map(person => (
            <StorageRow key={person.id} title={person.label} value={storageSize(person.bytes)} icon={user} hue="pink"
              testID={`${testID}-person-${person.id}`} />
          )) : (
            <StorageRow title={t`Other People`} value={storageSize(others.total)} icon={users} hue="pink" testID={`${testID}-others`} />
          )}
        </StorageGroup>
      )}
      {isOverview && (system !== undefined || reserve !== undefined) && (
        <StorageGroup title={t`System`} testID={`${testID}-system`}>
          {system !== undefined && <StorageRow title={t`Operating System`} value={storageSize(system)} icon={hardDrive} isFirst testID={`${testID}-os`} />}
          {reserve !== undefined && <StorageRow title={t`Reserved Space`} detail={t`For updates and emergencies`}
            value={storageSize(reserve)} icon={clock} isFirst={system === undefined} testID={`${testID}-reserve`} />}
        </StorageGroup>
      )}
    </Layout>
  );
};
