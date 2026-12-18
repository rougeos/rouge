import { useState } from "react";
import { Sidebar, type SidebarSection } from "@rouge-kit/components";
import { archive, fileText, inbox, send, star } from "@rouge-kit/icons";

const SECTIONS: SidebarSection[] = [
  {
    id: "mail",
    items: [
      { id: "inbox", label: "Inbox", icon: inbox, badge: 3 },
      { id: "starred", label: "Starred", icon: star },
      { id: "sent", label: "Sent", icon: send },
    ],
  },
  {
    id: "folders",
    title: "Folders",
    items: [
      { id: "work", label: "Work", icon: archive, children: [{ id: "reports", label: "Reports", icon: fileText }] },
      { id: "home", label: "Home", icon: archive },
    ],
  },
];

export function MailSidebar() {
  const [selected, setSelected] = useState("inbox");
  return (
    <view className="w-56 h-72 bg-chrome">
      <Sidebar label="Mailboxes" sections={SECTIONS} selected={selected} onSelect={setSelected} />
    </view>
  );
}
