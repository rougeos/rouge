// example:start
import { useState, type FC } from "react";
import {
  command, CommandScope, CommandWindow, defineShortcuts, input, item, separator, submenu, useCommandHandler, useCommandRegistry,
  type MenuBarMenu, type MenuItem,
} from "@rouge-kit/commands";
import { CommandButton, CommandContextMenu, CommandIconButton, CommandMenu, CommandMenuBar, Button, Column, Row } from "@rouge-kit/components";
import { star } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// Three commands: what the app can do, declared once.
const NewNote = command("file.new-note", { title: "New Note" });
const ToggleStar = command("note.toggle-star", { title: "Star" });
const SetColor = command("note.set-color", { title: "Color", input: input<{ readonly color: string }>() });

// The shortcut table: every command has an entry, or the types say which is missing. A command
// with an input has "none": a key cannot give it one (its menu items do).
const KEYMAP = defineShortcuts([NewNote, ToggleStar, SetColor], {
  "file.new-note": "Mod+N",
  "note.toggle-star": { default: "Mod+Shift+S", mac: "Mod+Ctrl+S" },
  "note.set-color": "none",
});

const COLORS: MenuItem[] = [
  item(SetColor, { input: { color: "red" }, title: "Red" }),
  item(SetColor, { input: { color: "blue" }, title: "Blue" }),
];

// The menu bar and the context menu: trees of commands.
const MENUS: MenuBarMenu[] = [
  { title: "File", items: [item(NewNote)] },
  { title: "Note", items: [item(ToggleStar), separator, submenu("Color", COLORS)] },
];

const CONTEXT: MenuItem[] = [item(ToggleStar), submenu("Color", COLORS)];

//
// Props.
//

interface NoteHandlersProps {
  readonly isStarred: boolean;
  readonly onStar: () => void;
  readonly onColor: (color: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-3
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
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

// A handler is a hook in a scope: here, the note's.
const NoteHandlers: FC<NoteHandlersProps> = props => {
  const { isStarred, onStar, onColor } = props;
  useCommandHandler(ToggleStar, onStar, { isChecked: isStarred });
  useCommandHandler(SetColor, (to) => onColor(to.color));
  return null;
};

// The window: its handler of New Note, the note's scope, and the controls and menus.
const Notes: FC = () => {
  const [count, setCount] = useState(1);
  const [isStarred, setStarred] = useState(false);
  const [color, setColor] = useState("none");
  useCommandHandler(NewNote, () => setCount((n) => n + 1));

  return (
    <Layout>
      <CommandScope name="note">
        <NoteHandlers isStarred={isStarred} onStar={() => setStarred((s) => !s)} onColor={setColor} />
        <Controls>
          <CommandButton command={NewNote} />
          <CommandIconButton command={ToggleStar} icon={star} />
          <CommandMenu label="Color" items={COLORS} trigger={(props) => <Button {...props}>Color</Button>} />
        </Controls>
        <CommandContextMenu label="Note" items={CONTEXT}>
          <Area>
            <Caption>Secondary-click here</Caption>
          </Area>
        </CommandContextMenu>
      </CommandScope>
      <Caption>{`${count} notes, ${isStarred ? "starred" : "not starred"}, color ${color}`}</Caption>
    </Layout>
  );
};

// One registry for the window; its menu bar is drawn from it.
export const NoteCommands: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);

  return (
    <CommandWindow registry={registry}>
      <Layout>
        <CommandMenuBar registry={registry} testID="notes-bar" title={(m, props) => <Button {...props}>{m.title}</Button>} />
        <Notes />
      </Layout>
    </CommandWindow>
  );
};
// example:end
