// At the top of Storage while the account's own free space is low. The two steps and their titles
// are the desktop notification's (T3118). It has no Close: it goes when there is room again.
import type { FC } from "react";
import { Column, Section, SectionRow } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { storageSize } from "./storageSize.ts";
import { StorageTile } from "./storageTile.tsx";

//
// Constants.
//

const LOW = 10_000_000_000;
const ALMOST_FULL = 2_000_000_000;

//
// Props.
//

interface StorageNoticeProps {
  /** The person's own free space, not the disk's. Absent while it is not known. */
  readonly free: number | undefined;
  /** The sizes are not there yet, so the text does not point to them. */
  readonly isMeasuring: boolean;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
`;

//
// Component.
//

export const StorageNotice: FC<StorageNoticeProps> = props => {
  const { free, isMeasuring, testID } = props;

  if (free === undefined || free >= LOW) {
    return null;
  }
  const size = storageSize(free);
  const isAlmostFull = free < ALMOST_FULL;
  const title = isAlmostFull ? t`The disk is almost full` : t`Disk space is low`;
  const detail = isAlmostFull
    ? t`${size} is left. Apps may not be able to save your work. Delete files you no longer need, or uninstall an app.`
    : isMeasuring
      ? t`${size} is left. Once it is used up, apps may not be able to save your work.`
      : t`${size} is left. Once it is used up, apps may not be able to save your work. Your largest files and apps are below.`;

  return (
    <Layout role="status" aria-label={title} aria-description={detail} testID={testID}>
      <Section>
        <SectionRow label={title} detail={detail} isWarning={isAlmostFull}
          picture={<StorageTile icon={triangleAlert} hue={isAlmostFull ? "orange" : "gold"} />} />
      </Section>
    </Layout>
  );
};
