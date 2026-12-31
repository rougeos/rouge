import type { FC } from "react";
import { useCommandHandler, useCommandPlace } from "@rouge-kit/commands";
import { Button, CommandButton, CommandIconButton, CommandMenuBar, IconButton, JoinedButtons, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { panelLeft, maximize, zoomIn, zoomOut } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { ActualSize, NextPage, PreviousPage, ZoomIn, ZoomOut, ZoomToFit } from "./commands.ts";

//
// Props.
//

interface PreviewToolbarProps {
  readonly title: Text;
  readonly subtitle: Text | undefined;
  readonly page: number;
  readonly count: number;
  readonly isSidebarVisible?: boolean;
  readonly scale: number | undefined;
  readonly canZoomOut: boolean;
  readonly canZoomIn: boolean;
  readonly testID: string;
  readonly onToggleSidebar?: () => void;
  readonly onPage?: (page: number) => void;
  readonly onZoom: (step: -1 | 1) => void;
  readonly onScale: (scale: number | undefined) => void;
}

//
// Component.
//

export const PreviewToolbar: FC<PreviewToolbarProps> = props => {
  const { title, subtitle, page, count, isSidebarVisible, scale, canZoomOut, canZoomIn, testID, onToggleSidebar, onPage, onZoom, onScale } = props;
  const { registry } = useCommandPlace();
  const canScale = canZoomIn || canZoomOut;
  useCommandHandler(PreviousPage, () => onPage?.(page - 1), { isEnabled: !!onPage && page > 1 });
  useCommandHandler(NextPage, () => onPage?.(page + 1), { isEnabled: !!onPage && page < count });
  useCommandHandler(ZoomOut, () => onZoom(-1), { isEnabled: canZoomOut });
  useCommandHandler(ZoomIn, () => onZoom(1), { isEnabled: canZoomIn });
  useCommandHandler(ActualSize, () => onScale(1), { isEnabled: canScale });
  useCommandHandler(ZoomToFit, () => onScale(undefined), { isChecked: canScale && scale === undefined });

  return (
    <Toolbar label={title} testID={testID}>
      {count > 1 && onToggleSidebar ? (
        <IconButton
          icon={panelLeft}
          label={t`Page Thumbnails`}
          isChecked={isSidebarVisible}
          testID={`${testID}-sidebar`}
          onPress={onToggleSidebar}
        />
      ) : undefined}
      <ToolbarTitle title={title} subtitle={subtitle} testID={`${testID}-title`} />
      <ToolbarSpace />
      <CommandMenuBar
        registry={registry}
        testID={`${testID}-menus`}
        title={menu => <Button variant="light" isBare>{menu.title}</Button>}
      />
      <JoinedButtons label={t`Zoom`} testID={`${testID}-zoom`}>
        <CommandIconButton command={ZoomOut} icon={zoomOut} testID={`${testID}-out`} />
        <CommandButton command={ActualSize} testID={`${testID}-actual`} />
        <CommandIconButton command={ZoomIn} icon={zoomIn} testID={`${testID}-in`} />
      </JoinedButtons>
      <CommandIconButton command={ZoomToFit} icon={maximize} testID={`${testID}-fit`} />
    </Toolbar>
  );
};
