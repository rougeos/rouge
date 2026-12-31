// A saved city, found again by its number in the list that the system carries (T2962).
import { useEffect, useState, useSyncExternalStore } from "react";
import { languageTag, useLocale } from "@rouge-kit/intl";
import { cityLooker, type CityLookup } from "./cities.ts";

/** For anything but `city`, keep and show the saved name. */
export function useCity(number: number | undefined): CityLookup {
  const language = languageTag(useLocale().language);
  const [looker] = useState(cityLooker);
  const lookup = useSyncExternalStore(looker.subscribe, () => looker.current(number, language));
  useEffect(() => looker.ask(number, language), [looker, number, language]);
  return lookup;
}
