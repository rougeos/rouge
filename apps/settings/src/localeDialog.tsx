import { useMemo, useState, type FC } from "react";
import { Column, Dialog, List, SearchField } from "@rouge-kit/components";
import { languageTag, t, useLocale, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { localeNames, plainText } from "./locales.ts";

//
// Props.
//

export interface LocaleDialogProps {
  readonly title: Text;
  readonly confirmLabel: Text;
  /** A choice that is no locale, over the list: the computer's language, formats that follow. */
  readonly first: { readonly value: string; readonly title: Text; readonly accessory: string | undefined } | undefined;
  readonly locales: readonly string[];
  /** Selected as the dialog opens. */
  readonly defaultValue: string | undefined;
  readonly testID: string;
  readonly onCancel: () => void;
  readonly onChoose: (value: string) => void;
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

// A long list of locales with a search field, by each one's names.
export const LocaleDialog: FC<LocaleDialogProps> = props => {
  const { title, confirmLabel, first, locales, defaultValue, testID, onCancel, onChoose } = props;
  const { language } = useLocale();
  const [query, setQuery] = useState("");
  const [chosen, setChosen] = useState(defaultValue);

  const named = useMemo(() => {
    const tag = languageTag(language);
    const { compare } = new Intl.Collator(tag);
    return locales.map(value => {
      const { name, own } = localeNames(value, tag);
      return { value, title: name, accessory: own, text: plainText(`${name} ${own ?? ""} ${value}`) };
    }).toSorted((a, b) => compare(a.title, b.title));
  }, [locales, language]);
  const words = plainText(query).split(/\s+/).filter(word => word !== "");
  const all = first ? [{ ...first, text: plainText(`${String(first.title)} ${first.accessory ?? ""}`) }, ...named] : named;
  const found = all.filter(({ text }) => words.every(word => text.includes(word)));
  // Whoever has typed a name goes on with Return.
  const selected = found.find(one => one.value === chosen) ?? (words.length > 0 ? found[0] : undefined);

  return (
    <Dialog title={title} confirmLabel={confirmLabel} isConfirmDisabled={!selected} testID={testID}
      onCancel={onCancel} onConfirm={() => selected && onChoose(selected.value)}>
      <SearchField label={t`Search Languages`} value={query} testID={`${testID}-search`} onChange={setQuery} />
      <Found role="none">
        <List label={title} selectionMode="single" selected={selected ? [selected.value] : []} contentKey={query}
          emptyText={t`No Languages Found`} testID={`${testID}-list`}
          items={found.map(one => ({ id: one.value, title: one.title, accessory: one.accessory }))}
          onSelectionChange={([id]) => setChosen(id)} />
      </Found>
    </Dialog>
  );
};
