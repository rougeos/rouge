// One row for sidebar items with a title and a preview (T1593): the same list in Messages, Notes
// and Mail.
import { entry } from "@rouge-kit/canvas";
import { SidebarItems } from "./sidebarItems.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Sidebars";

//
// Entries.
//

export const Items = entry("Sidebar items", () => <SidebarItems width={280} />,
  { group: GROUP, size: [920, 580], padding: 24, background: "window" });

export const Narrow = entry("Sidebar items, narrow", () => <SidebarItems width={200} />,
  { group: GROUP, size: [680, 580], padding: 24, background: "window" });
