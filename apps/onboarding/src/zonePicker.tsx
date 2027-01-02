import { useLayoutEffect, useState, type FC } from "react";
import { Column, List, SearchField } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { City } from "@rouge-kit/system";
import { zoneChoice, type ZoneChoice } from "./computerAnswers.ts";
import { useZonePicker } from "./useZonePicker.ts";

//
// Types.
//

interface ZoneRow {
  readonly id: string;
  readonly title: string;
  readonly accessory: string | undefined;
  readonly choice: ZoneChoice | undefined;
  readonly isDisabled: boolean;
}

//
// Props.
//

interface ZonePickerProps {
  readonly value: ZoneChoice | undefined;
  readonly suggestion: string | undefined;
  readonly zones: readonly string[];
  readonly isDisabled: boolean;
  readonly onChange: (choice: ZoneChoice) => void;
  /** The search holds words and none of its results is the choice: nothing may go on with another. */
  readonly onAwaitingPickChange: (isAwaitingPick: boolean) => void;
}

//
// Style.
//

const Picker = tiwi(Column)`
  gap-2
`;

// Six 34 pt rows, the list's 3 pt at each end and the panel's 8 pt inset.
const Cities = tiwi(Column)`
  h-[226px]
  shrink-0
  p-2
  rounded-xl
  corner-continuous
  bg-fill-1
`;

const Current = tiwi.text`
  h-[16px]
  text-[13px]
  leading-[16px]
  text-secondary-solid
  text-center
`;

//
// Component.
//

const utc = "Etc/UTC";
const regionAndCountry = (city: City) =>
  city.region ? t.string`${city.region}, ${city.countryName}` : city.countryName;

export const ZonePicker: FC<ZonePickerProps> = (props) => {
  const { value, suggestion, zones, isDisabled, onChange, onAwaitingPickChange } = props;
  const [query, setQuery] = useState("");
  const { search, saved } = useZonePicker(query, value?.number);
  const selected = value?.number === undefined ? value?.zone : `city-${value.number}`;
  const name = saved?.name ?? value?.city;
  const items: ZoneRow[] = [];
  const listed = (zone: string | undefined): zone is string =>
    !!zone && zone !== "UTC" && zones.includes(zone);
  const isIdle = search.kind === "idle";
  const hasMore = search.kind === "value" && search.hasMore;
  if (isIdle && listed(suggestion)) {
    const title = selected === suggestion && name ? name : zoneChoice(suggestion).city;
    items.push({
      id: suggestion,
      title,
      isDisabled,
      choice: { zone: suggestion, city: title },
      accessory: t.string`Suggested`,
    });
  }
  if (listed(utc) && (isIdle ? suggestion !== utc : query.trim().toUpperCase() === "UTC")) {
    items.push({
      id: utc,
      title: "UTC",
      isDisabled,
      choice: { zone: utc, city: "UTC" },
      accessory: undefined,
    });
  }
  // Several cities share a zone. Keep the exact choice when the field is cleared or the page reopens.
  if (
    isIdle &&
    value &&
    selected &&
    listed(value.zone) &&
    !items.some((row) => row.id === selected)
  ) {
    items.push({
      id: selected,
      title: saved?.name ?? value.city,
      choice: value,
      accessory: saved && regionAndCountry(saved),
      isDisabled,
    });
  }
  if (search.kind === "value") {
    for (const city of search.cities) {
      const choice = listed(city.zone)
        ? { zone: city.zone, city: city.name, number: city.number }
        : undefined;
      items.push({
        id: `city-${city.number}`,
        title: city.name,
        accessory: regionAndCountry(city),
        choice,
        isDisabled: isDisabled || search.isOutdated || !choice,
      });
    }
  }

  const isAwaitingPick = query.trim() !== "" && !items.some((row) => row.id === selected && !row.isDisabled);
  useLayoutEffect(() => {
    onAwaitingPickChange(isAwaitingPick);
    return () => onAwaitingPickChange(false);
  }, [isAwaitingPick, onAwaitingPickChange]);

  const choose = (id: string) => {
    const row = items.find((item) => item.id === id);
    if (row?.choice && !row.isDisabled) {
      onChange(row.choice);
    }
  };

  // Return is the field's only while it has a city to choose; after that it is the default button's.
  const only = query.trim() && !hasMore && items.length === 1 ? items[0] : undefined;
  const choosable = only && only.choice && !only.isDisabled && only.id !== selected ? only : undefined;

  return (
    <Picker>
      <SearchField
        value={query}
        label={t`Search cities`}
        size="large"
        isDisabled={isDisabled}
        testID="setup-city"
        onChange={setQuery}
        onSubmit={
          choosable &&
          ((text) => {
            if (text === query) {
              choose(choosable.id);
            }
          })
        }
      />
      <Cities>
        <List
          label={t`Time zone`}
          items={items}
          selected={selected ? [selected] : []}
          size="large"
          rowHeight={34}
          reveal={selected}
          contentKey={query}
          emptyText={
            isIdle
              ? t`Search cities`
              : search.kind === "noList"
                ? t`City list unavailable`
                : search.kind === "unknown"
                  ? t`Searching…`
                  : t`No cities found`
          }
          testID="setup-zone"
          onSelectionChange={(ids) => {
            if (ids[0]) {
              choose(ids[0]);
            }
          }}
        />
      </Cities>
      <Current role="status">
        {hasMore ? (
          <Tr>Type more to narrow the search</Tr>
        ) : name ? (
          <Tr>Selected time zone · {name}</Tr>
        ) : undefined}
      </Current>
    </Picker>
  );
};
