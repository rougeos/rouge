// Two sidebars, one narrow and one wide, whose rows end with a word or a count beside a button, for
// the check of what gives way (test/sidebar_badge.py, T1974).
import { type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { folder, x } from "@rouge-kit/icons";
import { Row, Sidebar, type SidebarAction, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const REMOVE: SidebarAction[] = [{ id: "remove", label: "Remove", icon: x }];
const LONG = "Quarterly Reports and Budgets";
const SECTIONS: SidebarSection[] = [{ id: "fav", title: "Favorites", items: [
  { id: "vault", label: "Vault", icon: folder, badge: "Nicht verfügbar" },
  { id: "long", label: LONG, icon: folder, badge: "Away" },
  { id: "count", label: LONG, icon: folder, badge: 12 },
  { id: "digits", label: LONG, icon: folder, badge: "1,204" },
  { id: "open", label: LONG, icon: folder, badge: "Away", badgeLabel: "Not connected", children: [{ id: "child", label: "Child" }] },
  { id: "pair", label: "Vault", icon: folder, badge: "Nicht verfügbar", shortBadge: "Away" },
  { id: "neither", label: "Vault", icon: folder, badge: "Nicht verfügbar", shortBadge: "Not connected" },
] }];
const WIDTHS = [160, 420] as const;

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  h-[320px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    {WIDTHS.map(width => (
      <Pane key={width} style={{ w: width }}>
        <Sidebar label="Places" sections={SECTIONS} actions={REMOVE} actionsShown="always" testID={`sb${width}`} />
      </Pane>
    ))}
  </Page>
);

render(<App />);
