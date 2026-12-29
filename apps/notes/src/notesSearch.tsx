import type { FC } from "react";
import { useCommand } from "@rouge-kit/commands";
import { Column, IconButton, Row, SearchField } from "@rouge-kit/components";
import { squarePen } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { NewNote } from "./commands.ts";

//
// Props.
//

interface NotesSearchProps {
  readonly search: string;
  readonly testID: string;
  readonly onSearch: (query: string) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  shrink-0
  items-center
  gap-2
  px-2.5
  pb-2
`;

const Field = tiwi(Column)`
  flex-1
`;

//
// Component.
//

export const NotesSearch: FC<NotesSearchProps> = props => {
  const { search, testID, onSearch } = props;
  const create = useCommand(NewNote);

  return (
    <Layout role="none">
      <Field role="none">
        <SearchField
          value={search}
          label={t`Search Notes`}
          placeholder={t`Search`}
          size="large"
          testID={`${testID}-search`}
          onChange={onSearch}
        />
      </Field>
      <IconButton
        label={create.title}
        icon={squarePen}
        size="large"
        isDisabled={!create.isEnabled}
        shortcut={create.shortcut}
        testID={`${testID}-new`}
        onPress={() => create.invoke()}
      />
    </Layout>
  );
};
