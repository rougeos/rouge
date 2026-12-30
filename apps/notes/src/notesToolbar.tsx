import type { FC } from "react";
import { useCommand, useCommandHandler } from "@rouge-kit/commands";
import { Button, IconButton, SearchField, Toolbar, ToolbarSpace, ToolbarTitle } from "@rouge-kit/components";
import { panelLeft, squarePen } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NewNote } from "./commands.ts";

//
// Props.
//

interface NotesToolbarProps {
  readonly count: number;
  readonly canCreate: boolean;
  readonly showsList: boolean;
  readonly search?: {
    readonly value: string;
    readonly onChange: (value: string) => void;
  };
  readonly testID: string;
  readonly onToggleList: (() => void) | undefined;
  readonly onCreate: () => void;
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

export const NotesToolbar: FC<NotesToolbarProps> = props => {
  const { count, canCreate, showsList, search, testID, onToggleList, onCreate } = props;
  useCommandHandler(NewNote, onCreate, { isEnabled: canCreate });
  const create = useCommand(NewNote);

  return (
    <Toolbar label={t`Notes`} testID={testID}>
      {onToggleList ? (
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
      {search ? (
        <>
          <SearchBox>
            <SearchField
              value={search.value}
              label={t`Search Notes`}
              placeholder={t`Search`}
              variant="light"
              testID={`${testID}-search`}
              onChange={search.onChange}
            />
          </SearchBox>
          <IconButton
            label={create.title}
            icon={squarePen}
            isDisabled={!create.isEnabled}
            shortcut={create.shortcut}
            testID={`${testID}-new`}
            onPress={() => create.invoke()}
          />
        </>
      ) : (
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
      )}
    </Toolbar>
  );
};
