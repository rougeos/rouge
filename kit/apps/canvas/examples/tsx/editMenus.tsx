// example:start
import { useState, type FC } from "react";
import { Button, Column, ContextMenu, Menu, Row, type MenuEntry } from "@rouge-kit/components";
import { clipboard, copy, scissors, trash } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const EDIT: MenuEntry[] = [
  { value: "cut", label: "Cut", icon: scissors, shortcut: "Mod+X" },
  { value: "copy", label: "Copy", icon: copy, shortcut: "Mod+C" },
  { value: "paste", label: "Paste", icon: clipboard, shortcut: "Mod+V" },
  { separator: true },
  {
    value: "share", label: "Share", submenu: [
      { value: "mail", label: "Mail" },
      { value: "messages", label: "Messages" },
    ],
  },
  { separator: true },
  { value: "delete", label: "Delete", icon: trash, shortcut: "Mod+Backspace", isDestructive: true },
];

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-3
`;

const Triggers = tiwi(Row)`
  items-center
  gap-4
`;

const Area = tiwi(Row)`
  items-center
  justify-center
  w-48
  h-20
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const EditMenus: FC = () => {
  const [chosen, setChosen] = useState("nothing yet");

  return (
    <Layout>
      <Triggers>
        <Menu label="Edit" entries={EDIT} onAction={setChosen} trigger={(props) => <Button {...props}>Edit</Button>} />
        <ContextMenu label="Edit" entries={EDIT} onAction={setChosen}>
          <Area>
            <Caption>Secondary-click here</Caption>
          </Area>
        </ContextMenu>
      </Triggers>
      <Caption>Chose: {chosen}</Caption>
    </Layout>
  );
};
// example:end
