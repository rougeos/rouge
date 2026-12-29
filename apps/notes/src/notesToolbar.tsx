import type { FC } from "react";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { Button, IconButton, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { panelLeft, squarePen } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { NewNote } from "./commands.ts";

//
// Props.
//

interface NotesToolbarProps {
  readonly count: number;
  readonly canCreate: boolean;
  readonly showsList: boolean;
  readonly hasSidebarActions: boolean;
  readonly testID: string;
  readonly onToggleList: () => void;
  readonly onCreate: () => void;
}

//
// Component.
//

export const NotesToolbar: FC<NotesToolbarProps> = props => {
  const { count, canCreate, showsList, hasSidebarActions, testID, onToggleList, onCreate } = props;
  useCommandHandler(NewNote, onCreate, { isEnabled: canCreate });
  const create = useCommand(NewNote);

  return (
    <Toolbar label={t`Notes`} testID={testID}>
      {count > 0 ? (
        <IconButton
          label={showsList ? t`Hide note list` : t`Show note list`}
          icon={panelLeft}
          testID={`${testID}-toggle`}
          onPress={onToggleList}
        />
      ) : undefined}
      <ToolbarTitle
        title={t`Notes`}
        subtitle={t`${plural(count, { one: "# note", other: "# notes" })} on this device`}
        testID={`${testID}-title`}
      />
      <ToolbarSpace />
      {!hasSidebarActions ? (
        <Button
          variant={count ? "light" : "primary"}
          icon={squarePen}
          isDisabled={!create.isEnabled}
          shortcut={create.shortcut}
          testID={`${testID}-new`}
          onPress={() => create.invoke()}
        >
          {create.title}
        </Button>
      ) : undefined}
    </Toolbar>
  );
};
