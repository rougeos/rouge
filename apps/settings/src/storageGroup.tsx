// T372's column of grouped rows, with a way into a longer list.
import type { FC, ReactNode } from "react";
import { Column } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { StorageRow, StorageRowLink } from "./storageRow.tsx";

//
// Props.
//

interface StorageGroupProps {
  readonly title: Text;
  readonly note?: Text;
  readonly testID: string;
  readonly onShowAll?: () => void;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1.5
  w-full
`;

const Title = tiwi.text`
  ps-1
  text-xs
  font-semibold
  text-primary
`;

const Panel = tiwi(Column)`
  w-full
  rounded-lg
  corner-continuous
  bg-fill-1
  px-3
`;

const Note = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
  px-1
`;

//
// Component.
//

export const StorageGroup: FC<StorageGroupProps> = props => {
  const { title, note, testID, onShowAll, children } = props;

  return (
    <Layout role="group" aria-label={title} testID={testID}>
      <Title role="heading">{title}</Title>
      <Panel role="none">
        {children}
        {onShowAll && (
          <StorageRowLink label={t`Show All ${title}`} testID={`${testID}-all`} onOpen={onShowAll}>
            <StorageRow title={t`Show All`} isFirst testID={`${testID}-all-title`} />
          </StorageRowLink>
        )}
      </Panel>
      {note && <Note>{note}</Note>}
    </Layout>
  );
};
