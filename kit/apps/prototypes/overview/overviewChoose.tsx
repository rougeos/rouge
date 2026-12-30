// The overview's prototype to try (T801): the switches, and the screen they change. The screen is drawn
// at two thirds of its size, so that it is whole in the preview's window; zoomed to 150% it is at its
// own size.
import { useEffect, type FC } from "react";
import { addKeyListener } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { OverviewControls } from "./overviewControls.tsx";
import { OverviewScreen } from "./overviewScreen.tsx";
import { useOverview, type OverviewStart } from "./useOverview.ts";

//
// Constants.
//

const SHARE = 2 / 3;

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
  gap-3
`;

//
// Component.
//

export const OverviewChoose: FC<OverviewChooseProps> = props => {
  const { start } = props;
  const overview = useOverview(start);
  const { isOpen, onOpenChange } = overview;

  useEffect(() => addKeyListener(e => {
    if (e.cmd || e.alt || e.ctrl || e.repeat) {
      return;
    }
    if (e.key.toLowerCase() === "o") {
      onOpenChange(!isOpen);
    } else if (e.key === "Escape" && isOpen) {
      onOpenChange(false);
    }
  }), [isOpen, onOpenChange]);

  return (
    <Layout>
      <OverviewControls overview={overview} />
      <OverviewScreen overview={overview} scale={SHARE} />
    </Layout>
  );
};
