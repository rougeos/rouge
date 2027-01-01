// What the stand-ins of the account service do with privacy answers and the personal setup (testing.ts,
// firstAccountTesting.ts), as the service does it.
import { isDeepStrictEqual } from "node:util";
import { placeForService, type AccountPlace } from "./firstAccountOperation.ts";

type Fields = Readonly<Record<string, unknown>>;

const isFields = (v: unknown): v is Fields => typeof v === "object" && v !== null && !Array.isArray(v);

const PLACE_FIELDS = ["city", "name", "latitude", "longitude"];

/** A place in the form that the service takes, with no field more. */
function isPlace(v: unknown): boolean {
  return isFields(v) && Object.keys(v).every((key) => PLACE_FIELDS.includes(key)) && placeForService(v as unknown as AccountPlace) !== undefined;
}

/** The form that takes a saved city away, in a change alone. */
const isNoPlace = (v: unknown) => isDeepStrictEqual(v, { city: 0, name: "", latitude: 0, longitude: 0 });

/** Whether this is `privacy` as the service takes it: in a change, or in a `create`. */
export function isPrivacy(v: unknown, isChange: boolean): v is Fields {
  if (!isFields(v)) return false;
  return Object.entries(v).every(([key, value]) => {
    if (key === "location" || key === "usage" || key === "errors") return typeof value === "boolean";
    return key === "place" && (isPlace(value) || (isChange && isNoPlace(value)));
  });
}

/** A new account's: no city with location on. */
export function isFirstPrivacy(v: unknown): boolean {
  return isPrivacy(v, false) && !(v.location === true && v.place !== undefined);
}

/** `saved` with what a change names, or the `field` of the service's refusal (`value`): `privacy` for a form
 *  that it does not take, `place` for a city while location is on, in the call or saved. */
export function privacyAfter(saved: unknown, asked: unknown): { readonly after: Fields } | { readonly refused: "privacy" | "place" } {
  if (!isPrivacy(asked, true)) return { refused: "privacy" };
  if (asked.location === true && asked.place !== undefined) return { refused: "place" };
  const after: Record<string, unknown> = { ...(saved as Fields | undefined), ...asked };
  if (asked.location === true || isNoPlace(asked.place)) delete after.place;
  else if (asked.place !== undefined) {
    const place = asked.place as AccountPlace;
    const rounded = (degrees: number) => Math.round(degrees * 100) / 100;
    after.place = { ...place, latitude: rounded(place.latitude), longitude: rounded(place.longitude) };
  }
  return after.location === true && after.place !== undefined ? { refused: "place" } : { after };
}
