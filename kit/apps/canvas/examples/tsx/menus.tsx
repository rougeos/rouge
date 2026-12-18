import { useState } from "react";
import { Button, Column, ContextMenu, Menu, Row, Text, type MenuEntry } from "@rouge-kit/components";
import { clipboard, copy, scissors, trash } from "@rouge-kit/icons";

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
  { value: "delete", label: "Delete", icon: trash, shortcut: "Mod+Backspace", destructive: true },
];

export function EditMenus() {
  const [chosen, setChosen] = useState("nothing yet");
  return (
    <Column $gap="3" $align="start">
      <Row $gap="4">
        <Menu label="Edit" entries={EDIT} onAction={setChosen} trigger={(props) => <Button {...props}>Edit</Button>} />
        <ContextMenu label="Edit" entries={EDIT} onAction={setChosen}>
          <view className="flex items-center justify-center w-48 h-20 rounded-lg corner-continuous bg-fill-2">
            <Text $tone="secondary">Secondary-click here</Text>
          </view>
        </ContextMenu>
      </Row>
      <Text $tone="secondary">Chose: {chosen}</Text>
    </Column>
  );
}
