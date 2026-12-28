import type { FC } from "react";
import { useCommandHandler, useCommandPlace } from "@rouge-kit/commands";
import { Button, CommandButton, CommandIconButton, CommandMenuBar, JoinedButtons, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { chevronLeft, chevronRight, maximize, zoomIn, zoomOut } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { ActualSize, NextPage, PreviousPage, ZoomIn, ZoomOut, ZoomToFit } from "../commands.ts";

//
// Props.
//

interface PreviewToolbarProps {
  readonly title: Text;
  readonly subtitle: Text | undefined;
  readonly page: number;
  readonly count: number;
  readonly scale: number | undefined;
  readonly canZoomOut: boolean;
  readonly canZoomIn: boolean;
  readonly testID: string;
  readonly onPage: (page: number) => void;
  readonly onZoom: (step: -1 | 1) => void;
  readonly onScale: (scale: number | undefined) => void;
}

//
// Component.
//

export const PreviewToolbar: FC<PreviewToolbarProps> = props => {
  const { title, subtitle, page, count, scale, canZoomOut, canZoomIn, testID, onPage, onZoom, onScale } = props;
  const { registry } = useCommandPlace();
  const canScale = canZoomIn || canZoomOut;
  useCommandHandler(PreviousPage, () => onPage(page - 1), { isEnabled: page > 1 });
  useCommandHandler(NextPage, () => onPage(page + 1), { isEnabled: page < count });
  useCommandHandler(ZoomOut, () => onZoom(-1), { isEnabled: canZoomOut });
  useCommandHandler(ZoomIn, () => onZoom(1), { isEnabled: canZoomIn });
  useCommandHandler(ActualSize, () => onScale(1), { isEnabled: canScale });
  useCommandHandler(ZoomToFit, () => onScale(undefined), { isEnabled: canScale, isChecked: canScale && scale === undefined });

  return (
    <Toolbar label={title} testID={testID}>
      {count > 1 ? (
        <JoinedButtons label={t`Pages`} testID={`${testID}-pages`}>
          <CommandIconButton command={PreviousPage} icon={chevronLeft} testID={`${testID}-previous`} />
          <CommandIconButton command={NextPage} icon={chevronRight} testID={`${testID}-next`} />
        </JoinedButtons>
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
