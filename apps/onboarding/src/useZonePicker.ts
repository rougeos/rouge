import { controller } from "@rouge-kit/react";
import { useCity, useCitySearch, type City, type CitySearch } from "@rouge-kit/system";

//
// Types.
//

export interface ZonePickerController {
  readonly search: CitySearch;
  readonly saved: City | undefined;
}

//
// Controller.
//

export const useZonePicker = controller(function useZonePicker(
  query: string,
  number: number | undefined,
): ZonePickerController {
  const search = useCitySearch(query);
  const lookup = useCity(number);
  return { search, saved: lookup.kind === "city" ? lookup.city : undefined };
});
