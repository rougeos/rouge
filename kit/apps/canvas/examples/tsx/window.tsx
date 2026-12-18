import { IconButton, SearchField, Text, Toolbar, ToolbarGroup, ToolbarSpace, ToolbarTitle, WindowFrame } from "@rouge-kit/components";
import { panelLeft, plus, share } from "@rouge-kit/icons";

export function FilesWindow() {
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
          <view className="w-48">
            <SearchField variant="light" />
          </view>
        </Toolbar>
      }
    >
      <view className="flex grow items-center justify-center">
        <Text $tone="secondary">The window's content</Text>
      </view>
    </WindowFrame>
  );
}
