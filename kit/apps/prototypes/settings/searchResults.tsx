// Search results, in the page's place: one list, best first, the first marked as the one Return
// opens; the arrows move the mark. What was found is said to a screen reader as the words change,
// and each result as the arrows reach it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, SegmentedControl, Select, Switch } from "@rouge-kit/components";
import { placedOf } from "./catalog.ts";
import type { SearchHit, Target } from "./search.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { SearchResultRow } from "./searchResultRow.tsx";
import { canTurnInResult } from "./shown.ts";
import { strings } from "./strings.ts";
import { useSystem } from "./useSystem.ts";

//
// Types.
//

/** What pressing a result does: it goes to its page, or a switch or a choice is changed in it. */
export type ResultPress = "goes" | "changes";

//
// Props.
//

interface SearchResultsProps {
  readonly query: string;
  readonly hits: readonly SearchHit[];
  readonly selected: number;
  /** Whether the arrows have been used: then the one they reach is said. */
  readonly isWalking: boolean;
  readonly press: ResultPress;
  readonly whereOf: (hit: SearchHit) => string;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly testID: string;
  readonly onOpen: (target: Target) => void;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-0.5
  w-full
  max-w-[620px]
  self-center
  px-3
`;

const Said = tiwi.text`
  h-0
  overflow-hidden
  opacity-0
`;

const Empty = tiwi(Column)`
  items-center
  gap-1.5
  pt-24
  px-10
`;

const EmptyTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
  whitespace-normal
  text-center
`;

const EmptyHint = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  text-center
`;

//
// Component.
//

export const SearchResults: FC<SearchResultsProps> = props => {
  const { query, hits, selected, isWalking, press, whereOf, values, testID, onOpen, onChange } = props;
  const system = useSystem();

  if (hits.length === 0) {
    return (
      <Empty role="status" testID={`${testID}-empty`}>
        <EmptyTitle>{strings.noResults(query)}</EmptyTitle>
        <EmptyHint>{strings.noResultsHint}</EmptyHint>
      </Empty>
    );
  }

  const valueOf = (id: string): string | undefined => {
    const { control } = placedOf(id).setting;
    const value = values.get(id);
    if (control.kind === "switch") {
      return value === true ? strings.on : strings.off;
    }
    if (control.kind === "select" || control.kind === "segmented") {
      return String(value);
    }
    return (control.kind === "info" || control.kind === "link") && control.value !== "" ? control.value : undefined;
  };

  const controlOf = (id: string) => {
    const { setting } = placedOf(id);
    const { control, title } = setting;
    const value = values.get(id);
    const name = `${testID}-${id}-control`;
    if (canTurnInResult(setting, values, system)) {
      return <Switch label={title} isChecked={value === true} testID={name} onChange={(v) => onChange(id, v)} />;
    }
    // A choice that only an administrator changes is read here and changed on its page.
    if (id === "updates.channel" && !system.isAdministrator) {
      return undefined;
    }
    if (control.kind === "segmented") {
      return <SegmentedControl label={title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} testID={name} onChange={(v) => onChange(id, v)} />;
    }
    if (control.kind === "select") {
      return <Select label={title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} testID={name} onChange={(v) => onChange(id, v)} />;
    }
    return undefined;
  };

  const current = hits[Math.min(selected, hits.length - 1)]!;

  return (
    <Layout role="list" aria-label={strings.results} testID={testID}>
      <Said role="status">{isWalking ? strings.resultSaid(current.found.title, whereOf(current), selected + 1, hits.length) : strings.resultsSaid(hits.length, current.found.title, whereOf(current))}</Said>
      {hits.map((hit, i) => {
        const { found, by } = hit;
        const id = found.target.kind === "setting" ? found.target.id : undefined;
        const control = press === "changes" && id !== undefined ? controlOf(id) : undefined;
        return (
          <SearchResultRow key={found.key} title={found.title} where={by === undefined ? whereOf(hit) : strings.foundBy(whereOf(hit), by)}
            icon={found.icon} hue={found.hue} isSelected={i === selected} testID={`${testID}-${found.key}`} onPress={() => onOpen(found.target)}
            value={control !== undefined ? undefined : id !== undefined ? valueOf(id) : found.state}>
            {control}
          </SearchResultRow>
        );
      })}
    </Layout>
  );
};
