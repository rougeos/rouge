// Search results: the settings that answer what was typed, best first, each with where it lives
// in this structure (its area, and the thing when that is a step further in), drawn as it is in
// its pane: a switch can be turned in the result itself, anything else opens its pane with the
// setting marked. The first result is the one Return opens. Places whose own name answers come
// first, as rows to go to.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { chevronRight } from "@rouge-kit/icons";
import { Column, Icon, Pressable, Row, Switch } from "@rouge-kit/components";
import type { Thing } from "./catalog.ts";
import type { SearchHit } from "./search.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { AreaTile } from "./areaTile.tsx";
import { canTurnInResult } from "./shown.ts";
import { strings } from "./strings.ts";
import { useSystem } from "./useSystem.ts";

//
// Props.
//

interface SearchResultsProps {
  readonly query: string;
  readonly hits: readonly SearchHit[];
  readonly places: readonly Thing[];
  readonly whereOf: (id: string) => string;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly testID: string;
  readonly onOpen: (id: string) => void;
  readonly onOpenThing: (id: string) => void;
  readonly onChange: (id: string, value: SettingValue) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1
  w-full
  max-w-[620px]
  self-center
  px-6
`;

const Heading = tiwi.text`
  text-xs
  font-semibold
  text-primary
  px-2
  pt-3
  pb-1

  ${{
    first: "pt-0",
  }}
`;

const Hit = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-3
  px-2
  py-1.5
  rounded-md
  corner-continuous
  active:bg-fill-2

  ${{
    first: "bg-fill-2",
  }}
`;

const Texts = tiwi(Column)`
  grow
  shrink
`;

const Title = tiwi.text`
  text-xs
  text-primary
  truncate
`;

const Where = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate
`;

const End = tiwi(Row)`
  shrink-0
  items-center
  gap-2
  text-secondary
`;

const Value = tiwi.text`
  text-xs
  text-secondary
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
  const { query, hits, places, whereOf, values, testID, onOpen, onOpenThing, onChange } = props;
  const system = useSystem();

  if (hits.length === 0 && places.length === 0) {
    return (
      <Empty role="status" testID={`${testID}-empty`}>
        <EmptyTitle>{strings.noResults(query)}</EmptyTitle>
        <EmptyHint>{strings.noResultsHint}</EmptyHint>
      </Empty>
    );
  }

  return (
    <Layout role="list" aria-label={strings.results} testID={testID}>
      {places.length > 0 ? <Heading $first role="heading">{strings.places}</Heading> : null}
      {places.map((t) => (
        <Hit key={t.id} label={t.title} testID={`${testID}-place-${t.id}`} onPress={() => onOpenThing(t.id)}>
          <AreaTile icon={t.icon} hue={t.hue} size="medium" />
          <Texts role="none">
            <Title>{t.title}</Title>
            {t.summary != null ? <Where>{t.summary}</Where> : null}
          </Texts>
          <End role="none"><Icon icon={chevronRight} size={14} /></End>
        </Hit>
      ))}
      {hits.length > 0 ? <Heading $first={places.length === 0} role="heading">{strings.results}</Heading> : null}
      {hits.map((h, i) => {
        const { setting, thing } = h.placed;
        const control = setting.control;
        const value = values.get(setting.id);
        return (
          <Hit key={setting.id} label={setting.title} $first={i === 0 && places.length === 0} testID={`${testID}-${setting.id}`} onPress={() => onOpen(setting.id)}>
            <AreaTile icon={thing.icon} hue={thing.hue} size="medium" />
            <Texts role="none">
              <Title>{setting.title}</Title>
              <Where>{whereOf(setting.id)}</Where>
            </Texts>
            <End role="none">
              {canTurnInResult(setting, values, system) ? <Switch label={setting.title} isChecked={value === true} testID={`${testID}-${setting.id}-switch`} onChange={(v) => onChange(setting.id, v)} /> : null}
              {control.kind === "select" || control.kind === "segmented" ? <Value>{String(value)}</Value> : null}
              {control.kind === "info" || control.kind === "link" ? <Value>{control.value}</Value> : null}
              {!canTurnInResult(setting, values, system) ? <Icon icon={chevronRight} size={14} /> : null}
            </End>
          </Hit>
        );
      })}
    </Layout>
  );
};
