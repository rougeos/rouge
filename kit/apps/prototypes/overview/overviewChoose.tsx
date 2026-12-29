// The overview's prototype in one view (T801): the switches, and the screen they change.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { OverviewControls } from "./overviewControls.tsx";
import { OverviewScreen } from "./overviewScreen.tsx";
import { useOverview, type OverviewStart, type PressDoes } from "./useOverview.ts";

//
// Props.
//

interface OverviewChooseProps {
  readonly start: OverviewStart;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

//
// Component.
//

export const OverviewChoose: FC<OverviewChooseProps> = props => {
  const { start } = props;
  const overview = useOverview(start);
  const [pressDoes, setPressDoes] = useState<PressDoes>("goes");

  return (
    <Layout>
      <OverviewControls overview={overview} pressDoes={pressDoes} onPressDoesChange={setPressDoes} />
      <OverviewScreen overview={overview} pressDoes={pressDoes} />
    </Layout>
  );
};
