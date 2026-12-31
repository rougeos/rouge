import type { AccountPlace, AccountPrivacy } from "@rouge-kit/system";
import type { FirstAccountPrivacy } from "@rouge-kit/system/first-account";

export interface PrivacyDraft {
  readonly isLocationOn: boolean;
  readonly isUsageDataOn: boolean;
  readonly areErrorReportsOn: boolean;
  readonly cityName: string;
  readonly place?: AccountPlace;
}

// D576 applies to a new form only. A missing answer on an account never opts the person in.
export function privacyDraft(saved?: Partial<AccountPrivacy>): PrivacyDraft {
  if (saved === undefined) {
    return { isLocationOn: true, isUsageDataOn: true, areErrorReportsOn: true, cityName: "" };
  }
  const switches = {
    isLocationOn: saved.isLocationOn === true,
    isUsageDataOn: saved.isUsageDataOn === true,
    areErrorReportsOn: saved.areErrorReportsOn === true,
  };
  if (!switches.isLocationOn && saved.place) {
    return { ...switches, cityName: saved.place.name, place: saved.place };
  }
  return { ...switches, cityName: "" };
}

// A name being typed is a draft. Only an explicit selection identifies a city.
export function confirmPrivacy(draft: PrivacyDraft): FirstAccountPrivacy | undefined {
  const { isLocationOn, isUsageDataOn, areErrorReportsOn, cityName, place } = draft;
  if (isLocationOn || !cityName.trim()) {
    return { isLocationOn, isUsageDataOn, areErrorReportsOn };
  }
  if (!place || place.name !== cityName) {
    return undefined;
  }
  const { city, name, latitude, longitude } = place;
  return { isLocationOn, isUsageDataOn, areErrorReportsOn, place: { city, name, latitude, longitude } };
}
