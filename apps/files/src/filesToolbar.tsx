import type { FC } from "react";
import { Back, Forward, ShowQuickLook, useCommand, useCommandHandler } from "@rouge-kit/commands";
import { CommandIconButton, IconButton, JoinedButtons, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { chevronLeft, chevronRight, columns3, eye, folderPlus, layoutGrid, layoutList, minimize2, panelLeft, penLine } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { EnclosingFolder, NewFolder, NewWindow, Rename } from "./commands.ts";
import type { FilesView } from "./windowState.ts";

//
// Props.
//

export interface FilesToolbarProps {
  readonly title: Text;
  readonly subtitle?: Text;
  readonly search: string;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly hasParent: boolean;
  readonly actions?: {
    readonly view: FilesView;
    readonly isSidebarVisible: boolean;
    readonly canCreate: boolean;
    readonly canRename: boolean;
    readonly onToggleSidebar: () => void;
    readonly onChangeView: ((view: FilesView) => void) | undefined;
    readonly onNewWindow: (() => void) | undefined;
    readonly onNewFolder: () => void;
    readonly onRename: () => void;
  };
  readonly canQuickLook?: boolean;
  readonly isQuickLookOpen?: boolean;
  readonly testID: string;
  readonly onQuickLook?: () => void;
  readonly onSimplify?: () => void;
  readonly onStep: (by: -1 | 1) => void;
  readonly onParent: () => void;
  readonly onSearch: (value: string) => void;
}

//
// Style.
//

const SearchBox = tiwi.view`
  w-[180px]
  shrink
`;

//
// Component.
//

export const FilesToolbar: FC<FilesToolbarProps> = props => {
  const {
    title, subtitle, search, canGoBack, canGoForward, hasParent, actions, canQuickLook, isQuickLookOpen, testID,
    onQuickLook, onSimplify, onStep, onParent, onSearch,
  } = props;
  useCommandHandler(ShowQuickLook, () => onQuickLook?.(), { isEnabled: !!canQuickLook, isChecked: isQuickLookOpen });
  useCommandHandler(Back, () => onStep(-1), { isEnabled: canGoBack });
  useCommandHandler(Forward, () => onStep(1), { isEnabled: canGoForward });
  useCommandHandler(EnclosingFolder, onParent, { isEnabled: hasParent });
  useCommandHandler(NewWindow, () => actions?.onNewWindow?.(), { isEnabled: !!actions?.onNewWindow });
  useCommandHandler(NewFolder, () => actions?.onNewFolder(), { isEnabled: !!actions?.canCreate });
  useCommandHandler(Rename, () => actions?.onRename(), { isEnabled: !!actions?.canRename });
  const back = useCommand(Back);
  const forward = useCommand(Forward);

  return (
    <Toolbar label={title} testID={testID}>
      {actions && (
        <IconButton
          icon={panelLeft}
          label={t`Sidebar`}
          isChecked={actions.isSidebarVisible}
          testID={`${testID}-sidebar`}
          onPress={actions.onToggleSidebar}
        />
      )}
      <JoinedButtons label={t`Navigation`} testID={`${testID}-navigation`}>
        <IconButton icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />
        <IconButton icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} testID={`${testID}-forward`} onPress={() => forward.invoke()} />
      </JoinedButtons>
      <ToolbarTitle title={title} subtitle={subtitle} testID={`${testID}-title`} />
      <ToolbarSpace />
      {actions && (
        <>
          <JoinedButtons label={t`File Actions`} testID={`${testID}-actions`}>
            <CommandIconButton command={NewFolder} icon={folderPlus} testID={`${testID}-new-folder`} />
            <CommandIconButton command={Rename} icon={penLine} testID={`${testID}-rename`} />
          </JoinedButtons>
          <SegmentedControl<FilesView>
            label={t`View`}
            value={actions.view}
            options={[
              { value: "icons", label: t`Large Icons`, icon: layoutGrid, isIconOnly: true },
              { value: "list", label: t`List`, icon: layoutList, isIconOnly: true },
              { value: "columns", label: t`Columns`, icon: columns3, isIconOnly: true },
            ]}
            isDisabled={!actions.onChangeView}
            testID={`${testID}-view`}
            onChange={actions.onChangeView}
          />
        </>
      )}
      {onQuickLook && <CommandIconButton command={ShowQuickLook} icon={eye} testID={`${testID}-quick-look`} />}
      {onSimplify && <IconButton icon={minimize2} label={t`Show Simple Dialog`} testID={`${testID}-simplify`} onPress={onSimplify} />}
      <SearchBox>
        <SearchField variant="light" value={search} testID={`${testID}-search`} onChange={onSearch} />
      </SearchBox>
    </Toolbar>
  );
};
