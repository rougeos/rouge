import { useMemo, useState, type FC } from "react";
import { Column, Dialog, List, SearchField } from "@rouge-kit/components";
import { languageTag, t, useLocale } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { KeyboardLayout } from "@rouge-kit/system";

//
// Functions.
//

const idOf = ({ layout, variant }: KeyboardLayout) => `${layout}(${variant})`;

/** As it is searched: "Français" is found by "francais". */
const plain = (text: string) => text.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();

//
// Props.
//

export interface AddLayoutDialogProps {
  /** Those that can be added. */
  readonly layouts: readonly KeyboardLayout[];
  /** Previews only: what is typed in the search field. */
  readonly initialQuery?: string;
  readonly onCancel: () => void;
  readonly onAdd: (layout: KeyboardLayout) => void;
}

//
// Style.
//

const Found = tiwi(Column)`
  w-full
  h-[240px]
  overflow-hidden
  rounded-lg
  corner-continuous
  border-[0.5px]
  border-line-2
`;

//
// Component.
//

export const AddLayoutDialog: FC<AddLayoutDialogProps> = props => {
  const { layouts, initialQuery = "", onCancel, onAdd } = props;
  const { language } = useLocale();
  const [query, setQuery] = useState(initialQuery);
  const [chosen, setChosen] = useState<string>();

  const sorted = useMemo(() => {
    const { compare } = new Intl.Collator(languageTag(language));
    return layouts.toSorted((a, b) => compare(a.name, b.name)).map(one => ({ one, text: plain(`${one.name} ${one.englishName}`) }));
  }, [layouts, language]);
  const words = plain(query).split(/\s+/).filter(word => word !== "");
  const found = sorted.filter(({ text }) => words.every(word => text.includes(word))).map(({ one }) => one);
  // Whoever has typed a name goes on with Return.
  const selected = found.find(one => idOf(one) === chosen) ?? (words.length > 0 ? found[0] : undefined);

  return (
    <Dialog title={t`Add Keyboard Layout`} confirmLabel={t`Add`} isConfirmDisabled={!selected} testID="settings-keyboard-layouts"
      onCancel={onCancel} onConfirm={() => selected && onAdd(selected)}>
      <SearchField label={t`Search Layouts`} value={query} testID="settings-keyboard-layouts-search" onChange={setQuery} />
      <Found role="none">
        <List label={t`Keyboard Layouts`} selectionMode="single" selected={selected ? [idOf(selected)] : []} contentKey={query}
          emptyText={t`No Layouts Found`} testID="settings-keyboard-layouts-list"
          items={found.map((one, at) => ({
            id: idOf(one),
            title: one.name,
            // A few of different countries have one name, and stand together here.
            accessory: [found[at - 1], found[at + 1]].some(next => next?.name === one.name) ? one.layout.toUpperCase() : undefined,
          }))}
          onSelectionChange={([id]) => setChosen(id)} />
      </Found>
    </Dialog>
  );
};
