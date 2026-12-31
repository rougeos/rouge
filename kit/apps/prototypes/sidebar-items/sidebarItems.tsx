// Messages', Notes' and a mail app's sidebars side by side at one width: the one row of a
// sidebar's list (T1593).
import { type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CONVERSATIONS, MAIL, NOTES } from "./items.ts";
import { SidebarPane } from "./sidebarPane.tsx";

//
// Props.
//

interface SidebarItemsProps {
  /** The sidebars' width: Messages' 280, or a narrow one. */
  readonly width: number;
}

//
// Style.
//

const Panes = tiwi.view`
  flex
  flex-row
  gap-4
`;

//
// Component.
//

export const SidebarItems: FC<SidebarItemsProps> = props => {
  const { width } = props;

  return (
    <Panes role="none">
      <SidebarPane name="Messages" items={CONVERSATIONS} selected="theo" width={width} testID="side-messages" />
      <SidebarPane name="Notes" items={NOTES} selected="kitchen" width={width} testID="side-notes" />
      <SidebarPane name="Mail" items={MAIL} selected="ada" width={width} testID="side-mail" />
    </Panes>
  );
};
