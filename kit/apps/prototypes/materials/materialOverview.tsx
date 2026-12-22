// The material (T061) where it is used: a popup menu over a picture, a toolbar over scrolling
// content, a sidebar over content, and the desktop's menu bar and dock, each over something
// lively, in `bg-material` over `backdrop-material`. "Windows" shows the Materials desktop instead
// (materialsDesktop.tsx): two windows that move by their title bars, their frames in the material
// as the compositor will let them be drawn (T530), or opaque as a real window is drawn until then
// (the control in its menu bar). Light and dark are the canvas's appearance.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { MaterialScene } from "./materialScene.tsx";
import { MaterialMenu } from "./materialMenu.tsx";
import { MaterialToolbar } from "./materialToolbar.tsx";
import { MaterialSidebar } from "./materialSidebar.tsx";
import { MaterialMenuBar } from "./materialMenuBar.tsx";
import { MaterialsDesktop } from "./materialsDesktop.tsx";

//
// Types.
//

export type MaterialView = "surfaces" | "windows";

//
// Constants.
//

const VIEWS: { value: MaterialView; label: Text }[] = [
  { value: "surfaces", label: t`Surfaces` },
  { value: "windows", label: t`Windows` },
];

//
// Props.
//

interface MaterialOverviewProps {
  readonly defaultView: MaterialView;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
  w-[1200px]
`;

const Controls = tiwi(Row)`
  items-center
  justify-end
`;

const Scenes = tiwi(Row)`
  flex-wrap
  gap-6
`;

//
// Component.
//

export const MaterialOverview: FC<MaterialOverviewProps> = props => {
  const { defaultView } = props;
  const [view, setView] = useState(defaultView);

  return (
    <Layout>
      <Controls>
        <SegmentedControl label={t`Show`} options={VIEWS} value={view} testID="material-view" onChange={setView} />
      </Controls>
      {view === "windows" ? <MaterialsDesktop /> : (
        <Scenes>
          <MaterialScene title={t`A popup menu over a picture`} testID="material-scene-menu">
            <MaterialMenu />
          </MaterialScene>
          <MaterialScene title={t`A toolbar over scrolling content`} testID="material-scene-toolbar">
            <MaterialToolbar />
          </MaterialScene>
          <MaterialScene title={t`A sidebar over content`} testID="material-scene-sidebar">
            <MaterialSidebar />
          </MaterialScene>
          <MaterialScene title={t`The desktop's menu bar and dock`} testID="material-scene-menubar">
            <MaterialMenuBar />
          </MaterialScene>
        </Scenes>
      )}
    </Layout>
  );
};
