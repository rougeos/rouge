import type { FC } from "react";
import { NextPage, PreviousPage, useCommandHandler, useCommandPlace } from "@rouge-kit/commands";
import { Button, CommandButton, CommandIconButton, CommandMenuBar, IconButton, JoinedButtons, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { panelLeft, maximize, zoomIn, zoomOut } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { ActualSize, ZoomIn, ZoomOut, ZoomToFit } from "./commands.ts";

//
// Props.
//

interface PreviewToolbarProps {
  readonly title: Text;
  readonly subtitle: Text | undefined;
  readonly page: number;
  readonly count: number;
  readonly canReturnToTop?: boolean;
  readonly isSidebarVisible?: boolean;
  readonly scale: number | undefined;
  readonly canZoomOut: boolean;
  readonly canZoomIn: boolean;
  /** Whether the menus are drawn here; an app window's are in the desktop's menu bar. */
  readonly hasMenus: boolean;
  readonly testID: string;
  readonly onToggleSidebar?: () => void;
  readonly onTurn?: (by: -1 | 1) => void;
  readonly onZoom: (step: -1 | 1) => void;
  readonly onScale: (scale: number | undefined) => void;
}

//
// Component.
//

export const PreviewToolbar: FC<PreviewToolbarProps> = props => {
  const { title, subtitle, page, count, canReturnToTop, isSidebarVisible, scale, canZoomOut, canZoomIn, hasMenus, testID, onToggleSidebar, onTurn, onZoom, onScale } = props;
  const { registry } = useCommandPlace();
  const canScale = canZoomIn || canZoomOut;
  useCommandHandler(PreviousPage, () => onTurn?.(-1), { isEnabled: !!onTurn && (page > 1 || !!canReturnToTop) });
  useCommandHandler(NextPage, () => onTurn?.(1), { isEnabled: !!onTurn && page < count });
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
      {hasMenus && (
        <CommandMenuBar
          registry={registry}
          testID={`${testID}-menus`}
          title={menu => <Button variant="light" isBare>{menu.title}</Button>}
        />
      )}
      <JoinedButtons label={t`Zoom`} testID={`${testID}-zoom`}>
        <CommandIconButton command={ZoomOut} icon={zoomOut} testID={`${testID}-out`} />
        <CommandButton command={ActualSize} testID={`${testID}-actual`} />
        <CommandIconButton command={ZoomIn} icon={zoomIn} testID={`${testID}-in`} />
      </JoinedButtons>
      <CommandIconButton command={ZoomToFit} icon={maximize} testID={`${testID}-fit`} />
    </Toolbar>
  );
};
