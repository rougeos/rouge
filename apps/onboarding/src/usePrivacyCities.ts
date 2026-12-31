import { controller } from "@rouge-kit/react";
import { useCitySearch, type CitySearch } from "@rouge-kit/system";

//
// Types.
//

export interface PrivacyCitiesController {
  readonly search: CitySearch;
}

//
// Controller.
//

export const usePrivacyCities = controller(function usePrivacyCities(
  query: string,
): PrivacyCitiesController {
  const search = useCitySearch(query);
  return { search };
});
