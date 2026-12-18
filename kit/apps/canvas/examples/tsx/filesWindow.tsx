// example:start
import type { FC } from "react";
import { IconButton, Row, SearchField, Toolbar, ToolbarGroup, ToolbarSpace, ToolbarTitle, WindowFrame } from "@rouge-kit/components";
import { panelLeft, plus, share } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Search = tiwi.view`
  w-48
`;

const Content = tiwi(Row)`
  grow
  items-center
  justify-center
`;

const Placeholder = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const FilesWindow: FC = () => {
  return (
    <WindowFrame
      title="Files"
      width={640}
      height={260}
      toolbar={
        <Toolbar label="Files">
          <IconButton icon={panelLeft} label="Sidebar" />
          <ToolbarTitle title="Files" subtitle="12 items" />
          <ToolbarSpace />
          <ToolbarGroup label="Actions">
            <IconButton icon={plus} label="New Folder" />
            <IconButton icon={share} label="Share" />
          </ToolbarGroup>
          <Search>
            <SearchField variant="light" />
          </Search>
        </Toolbar>
      }
    >
      <Content>
        <Placeholder>The window's content</Placeholder>
      </Content>
    </WindowFrame>
  );
};
// example:end
