// The Storage page of the window (T802): the Settings app's storage pane, within the page's margins.
// The window holds which page of it is shown, so its Back, Forward and title serve the details too.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { StorageBreakdown, type StoragePage } from "../../../../apps/settings/src/storageBreakdown.tsx";

//
// Props.
//

interface StorageRoomProps {
  readonly page: StoragePage;
  readonly testID: string;
  readonly onOpen: (page: StoragePage) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-2
  pb-8
`;

//
// Component.
//

export const StorageRoom: FC<StorageRoomProps> = props => {
  const { page, testID, onOpen } = props;

  return (
    <Layout role="none" testID={`${testID}-room`}>
      <StorageBreakdown page={page} testID={testID} onOpen={onOpen} />
    </Layout>
  );
};
