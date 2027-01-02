import type { FC } from "react";
import { Back, Find, Forward, ShowQuickLook, Undo, useCommand, useCommandHandler } from "@rouge-kit/commands";
import { Button, CommandIconButton, IconButton, JoinedButtons, Menu, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { chevronLeft, chevronRight, columns3, eject, eye, folderPlus, layoutGrid, layoutList, minimize2, panelLeft } from "@rouge-kit/icons";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { EnclosingFolder, NewFolder, NewWindow } from "./commands.ts";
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
  readonly diskAction?: { readonly label: Text; readonly onPress: () => void };
  /** Present while the window shows Trash, in place of the folder's own actions. */
  readonly trashActions?: {
    readonly onPutBack: (() => void) | undefined;
    readonly onEmpty: (() => void) | undefined;
  };
  /** The Apps list's Group By (D553). */
  readonly grouping?: { readonly isByStatus: boolean; readonly onChange: (isByStatus: boolean) => void };
  readonly actions?: {
    readonly view: FilesView;
    readonly isSidebarVisible: boolean;
    readonly canCreate: boolean;
    readonly onToggleSidebar: () => void;
    readonly onChangeView: ((view: FilesView) => void) | undefined;
    readonly onNewWindow: (() => void) | undefined;
    readonly onNewFolder: () => void;
    readonly onUndo: (() => void) | undefined;
  };
  readonly canQuickLook?: boolean;
  readonly isQuickLookOpen?: boolean;
  readonly testID: string;
  readonly canFind: boolean;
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
    title, subtitle, search, canGoBack, canGoForward, hasParent, diskAction, trashActions, grouping, actions, canQuickLook, isQuickLookOpen, testID, canFind,
    onQuickLook, onSimplify, onStep, onParent, onSearch,
  } = props;
  useCommandHandler(ShowQuickLook, () => onQuickLook?.(), { isEnabled: !!canQuickLook, isChecked: isQuickLookOpen });
  useCommandHandler(Back, () => onStep(-1), { isEnabled: canGoBack });
  useCommandHandler(Forward, () => onStep(1), { isEnabled: canGoForward });
  useCommandHandler(EnclosingFolder, onParent, { isEnabled: hasParent });
  useCommandHandler(NewWindow, () => actions?.onNewWindow?.(), { isEnabled: !!actions?.onNewWindow });
  useCommandHandler(NewFolder, () => actions?.onNewFolder(), { isEnabled: !!actions?.canCreate });
  useCommandHandler(Undo, () => actions?.onUndo?.(), { isEnabled: !!actions?.onUndo });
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
      {diskAction && (
        <Button variant="light" icon={eject} label={diskAction.label} testID={`${testID}-eject`} onPress={diskAction.onPress}>
          <Tr>Eject Disk</Tr>
        </Button>
      )}
      {grouping && (
        <Menu
          label={t`Group By`}
          entries={[
            { value: "none", label: t`None`, isChecked: !grouping.isByStatus },
            { value: "status", label: t`Status`, isChecked: grouping.isByStatus },
          ]}
          testID={`${testID}-group-by`}
          trigger={<Button variant="light">{t`Group By`}</Button>}
          onAction={value => grouping.onChange(value === "status")}
        />
      )}
      {trashActions ? (
        <>
          <Button variant="light" isDisabled={!trashActions.onPutBack} testID={`${testID}-put-back`} onPress={trashActions.onPutBack}>
            <Tr>Put Back</Tr>
          </Button>
          <Button variant="light" isDisabled={!trashActions.onEmpty} testID={`${testID}-empty-trash`} onPress={trashActions.onEmpty}>
            <Tr>Empty Trash…</Tr>
          </Button>
        </>
      ) : actions && (
        <>
          <CommandIconButton command={NewFolder} icon={folderPlus} testID={`${testID}-new-folder`} />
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
        <SearchField findCommand={canFind ? Find : undefined} variant="light" value={search} testID={`${testID}-search`} onChange={onSearch} />
      </SearchBox>
    </Toolbar>
  );
};
