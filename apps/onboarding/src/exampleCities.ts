// The same small list in both setup canvases. Never open the machine’s city file.
import { fake } from "@rouge-kit/react";
import type { CitySearch } from "@rouge-kit/system";
import { fakeCities } from "@rouge-kit/system/testing";
import { usePrivacyCities } from "./usePrivacyCities.ts";
import { useZonePicker } from "./useZonePicker.ts";

function search(typed: string): CitySearch {
  const query = typed.trim().toLowerCase();
  if (!query) {
    return { kind: "idle" };
  }
  const cities = fakeCities.filter((city) =>
    [city.name, city.region, city.countryName].some((text) => text?.toLowerCase().includes(query)),
  );
  return { kind: "value", cities, hasMore: false, isOutdated: false };
}

export const exampleCities = [
  fake(usePrivacyCities, (typed) => ({ search: search(typed) })),
  fake(useZonePicker, (typed, number) => ({
    search: search(typed),
    saved: fakeCities.find((city) => city.number === number),
  })),
];
