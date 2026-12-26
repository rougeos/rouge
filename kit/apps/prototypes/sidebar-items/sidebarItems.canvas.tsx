// One row for sidebar items with a title and a preview (T1593): the same list in Messages, Notes
// and Mail, against what each passes today.
import { entry } from "@rouge-kit/canvas";
import { SidebarCompare } from "./sidebarCompare.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Sidebars";

//
// Entries.
//

export const Compare = entry("Sidebar items (compare)", () => <SidebarCompare width={280} />,
  { group: GROUP, size: [920, 640], padding: 24, background: "window" });

export const Narrow = entry("Sidebar items, narrow (compare)", () => <SidebarCompare width={200} />,
  { group: GROUP, size: [680, 640], padding: 24, background: "window" });
