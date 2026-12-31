// The overview's two layouts side by side over the same windows (T801), to compare at a glance. Each is
// drawn at a third of its size; zoomed to 200% it is as large as in the entry to try.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";
import { OverviewScreen } from "./overviewScreen.tsx";
import { useOverview } from "./useOverview.ts";

//
// Constants.
//

const SHARE = 1 / 3;

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-2
`;

const Side = tiwi(Column)`
  items-center
  gap-2
`;

const Name = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

//
// Component.
//

export const OverviewCompare: FC = () => {
  const places = useOverview({ layout: "places", set: "many", isOpen: true });
  const columns = useOverview({ layout: "columns", set: "many", isOpen: true });
  return (
    <Layout>
      <Side>
        <Name>{t`A, Places`}</Name>
        <OverviewScreen overview={places} scale={SHARE} isStill />
      </Side>
      <Side>
        <Name>{t`B, Columns`}</Name>
        <OverviewScreen overview={columns} scale={SHARE} isStill />
      </Side>
    </Layout>
  );
};
