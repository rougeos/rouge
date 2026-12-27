// The canvas's sidebar: the filter, the entries by group, the entry files that failed to load, and
// the count.
import { useCallback, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Checkbox, TextInput } from "@rouge-kit/components";
import { search } from "@rouge-kit/icons";
import { listedItems, type Item, type Loaded } from "./entries.ts";
import { EntryRow } from "./entryRow.tsx";
import type { Settings } from "./state.ts";

//
// Props.
//

interface CanvasSidebarProps {
  readonly items: Item[];
  readonly shown: Item[];
  readonly loaded: Loaded;
  readonly isLoading: boolean;
  readonly settings: Settings;
  readonly set: (p: Partial<Settings>) => void;
}

//
// Style.
//

const Panel = tiwi.view`
  flex
  flex-col
  w-64
  h-full
  bg-surface-2
`;

const FilterBox = tiwi.view`
  flex
  flex-col
  p-2
`;

const List = tiwi.scroll`
  grow
  min-h-0
  ps-2
  pe-2
`;

const GroupRow = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  ps-2
  pe-2
  mt-1
`;

const GroupTitle = tiwi.text`
  text-xs
  font-medium
  text-secondary
  truncate
`;

const FileError = tiwi.view`
  flex
  flex-col
  gap-0.5
  p-2
  my-1
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const FileName = tiwi.text`
  text-xs
  text-danger
  truncate
`;

const FileMessage = tiwi.text`
  text-xs
  text-secondary
`;

const ListEnd = tiwi.view`
  h-2
`;

const Footer = tiwi.view`
  flex
  flex-row
  items-center
  justify-between
  gap-2
  h-8
  ps-3
  pe-3
  border-t-hairline
  border-line-1
`;

const Count = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

//
// Component.
//

export const CanvasSidebar: FC<CanvasSidebarProps> = props => {
  const { items, shown, loaded, isLoading, settings, set } = props;
  // One handler for every row, so a selection re-renders only the two rows whose state changed.
  const onSelect = useCallback((id: string) => set({ selected: id }), [set]);
  const listed = listedItems(items, settings.showHidden).length;
  const hidden = items.length - listedItems(items, false).length;
  const rows: ReactNode[] = [];
  let group: string | null = null;
  for (const it of shown) {
    if (it.group !== group) {
      group = it.group;
      rows.push(
        <GroupRow key={`g:${group}`}>
          <GroupTitle>{group}</GroupTitle>
        </GroupRow>,
      );
    }
    rows.push(<EntryRow key={it.id} item={it} isSelected={it.id === settings.selected} onSelect={onSelect} />);
  }
  return (
    <Panel>
      <FilterBox>
        <TextInput testID="canvas-filter" label="Filter entries" placeholder="Filter" spelling="off" leading={search} isClearable value={settings.filter}
          onChange={(t) => set({ filter: t })} />
      </FilterBox>
      <List testID="canvas-list" role="listbox" aria-label="Entries">
        {rows}
        {loaded.errors.map((e) => (
          <FileError key={`e:${e.rel}`} testID={`file-error:${e.rel}`} role="alert" aria-label={e.message}>
            <FileName>{e.rel}</FileName>
            <FileMessage>{e.message}</FileMessage>
          </FileError>
        ))}
        <ListEnd />
      </List>
      <Footer>
        <Count testID="canvas-count">{isLoading ? "Loading entries…" : `${shown.length} of ${listed} entries`}</Count>
        {/* Hidden entries are checks' fixtures (the entry's `hidden` setting): listed on demand. */}
        {hidden > 0 ? (
          <Checkbox testID="canvas-show-hidden" size="small" isChecked={settings.showHidden} onChange={(v) => set({ showHidden: v })}>{`Show ${hidden} hidden`}</Checkbox>
        ) : null}
      </Footer>
    </Panel>
  );
};

