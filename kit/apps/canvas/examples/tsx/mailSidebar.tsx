// example:start
import { useState, type FC } from "react";
import { Sidebar, type SidebarSection } from "@rouge-kit/components";
import { archive, fileText, inbox, send, star } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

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

//
// Style.
//

const Pane = tiwi.view`
  w-56
  h-72
  bg-chrome
`;

//
// Component.
//

export const MailSidebar: FC = () => {
  const [selected, setSelected] = useState("inbox");

  return (
    <Pane>
      <Sidebar label="Mailboxes" sections={SECTIONS} selected={selected} onSelect={setSelected} />
    </Pane>
  );
};
// example:end
