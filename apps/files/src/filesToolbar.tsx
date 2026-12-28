import type { FC } from "react";
import { Back, Forward, ShowQuickLook, useCommand, useCommandHandler } from "@rouge-kit/commands";
import { CommandIconButton, IconButton, JoinedButtons, SearchField, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { chevronLeft, chevronRight, eye, minimize2 } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { EnclosingFolder } from "./commands.ts";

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
    title, subtitle, search, canGoBack, canGoForward, hasParent, canQuickLook, isQuickLookOpen, testID,
    onQuickLook, onSimplify, onStep, onParent, onSearch,
  } = props;
  useCommandHandler(ShowQuickLook, () => onQuickLook?.(), { isEnabled: !!canQuickLook, isChecked: isQuickLookOpen });
  useCommandHandler(Back, () => onStep(-1), { isEnabled: canGoBack });
  useCommandHandler(Forward, () => onStep(1), { isEnabled: canGoForward });
  useCommandHandler(EnclosingFolder, onParent, { isEnabled: hasParent });
  const back = useCommand(Back);
  const forward = useCommand(Forward);

  return (
    <Toolbar label={title} testID={testID}>
      <JoinedButtons label={t`Navigation`} testID={`${testID}-navigation`}>
        <IconButton icon={chevronLeft} label={back.title} shortcut={back.shortcut} isDisabled={!back.isEnabled} testID={`${testID}-back`} onPress={() => back.invoke()} />
        <IconButton icon={chevronRight} label={forward.title} shortcut={forward.shortcut} isDisabled={!forward.isEnabled} testID={`${testID}-forward`} onPress={() => forward.invoke()} />
      </JoinedButtons>
      <ToolbarTitle title={title} subtitle={subtitle} testID={`${testID}-title`} />
      <ToolbarSpace />
      {onQuickLook && <CommandIconButton command={ShowQuickLook} icon={eye} testID={`${testID}-quick-look`} />}
      {onSimplify && <IconButton icon={minimize2} label={t`Show Simple Dialog`} testID={`${testID}-simplify`} onPress={onSimplify} />}
      <SearchBox>
        <SearchField variant="light" value={search} testID={`${testID}-search`} onChange={onSearch} />
      </SearchBox>
    </Toolbar>
  );
};
