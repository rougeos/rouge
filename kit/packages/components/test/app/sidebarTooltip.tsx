// A sidebar whose rows carry tooltips, and one with none, for the check of a row's tooltip
// (test/sidebar_tooltip.py, T1974).
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { folder, x } from "@rouge-kit/icons";
import { Row, Sidebar, type SidebarAction, type SidebarItem, type SidebarSection } from "../../src/index.ts";
import { PaneMarginContext } from "../../src/window-context.ts";

//
// Constants.
//

const REMOVE: SidebarAction[] = [{ id: "remove", label: "Remove", icon: x }];
const filler = (from: number, count: number): SidebarItem[] =>
  Array.from({ length: count }, (_, i) => ({ id: `f${from + i}`, label: `Folder ${from + i}`, icon: folder, actions: [] }));
const SECTIONS: SidebarSection[] = [{ id: "fav", title: "Favorites", items: [
  { id: "home", label: "Home", icon: folder, actions: [] },
  { id: "away", label: "Vault", icon: folder, tooltip: "This disk is not connected", isOpenable: false },
  { id: "long", label: "Quarterly Reports and Budgets", icon: folder, tooltip: "Shared with the team" },
  { id: "plain", label: "Plain", icon: folder, actions: [] },
  { id: "kept", label: "Kept", icon: folder, tooltip: "Kept here", actions: [] },
  ...filler(0, 30),
  { id: "deep", label: "Deep", icon: folder, tooltip: "Far down", actions: [] },
  ...filler(30, 10),
] }];
const QUIET: SidebarSection[] = [{ id: "q", title: "Quiet", items: filler(100, 5) }];
const PANE: SidebarSection[] = [{ id: "p", title: "In a pane", items: [{ id: "away", label: "Vault", icon: folder, tooltip: "Not connected" }] }];

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-4
  pt-20
  ps-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[200px]
  h-[320px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <Pane>
      <Sidebar label="Places" sections={SECTIONS} actions={REMOVE} actionsShown="always" topInset={6} testID="st" />
    </Pane>
    <Pane>
      <Sidebar label="Quiet" sections={QUIET} testID="quiet" />
    </Pane>
    <Pane>
      {/* As in a window's pane, where the rows end at the sidebar's edge. */}
      <PaneMarginContext.Provider value={true}>
        <Sidebar label="Pane" sections={PANE} actions={REMOVE} actionsShown="always" testID="pane" />
      </PaneMarginContext.Provider>
    </Pane>
  </Page>
);

render(<App />);
