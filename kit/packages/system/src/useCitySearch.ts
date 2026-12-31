// The cities that what a person has typed finds, in the list that the system carries (T2962). Nothing that is
// typed leaves the computer.
import { useEffect, useState, useSyncExternalStore } from "react";
import { languageTag, useLocale } from "@rouge-kit/intl";
import { citySearcher, type CitySearch } from "./cities.ts";

/** The list is read at the first letter, and let go a while after the field is emptied or gone. */
export function useCitySearch(typed: string): CitySearch {
  const language = languageTag(useLocale().language);
  const [searcher] = useState(citySearcher);
  const search = useSyncExternalStore(searcher.subscribe, () => searcher.current(typed, language));
  useEffect(() => searcher.ask(typed, language), [searcher, typed, language]);
  return search;
}
