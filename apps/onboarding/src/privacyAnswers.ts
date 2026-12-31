// D576 applies to a new form only. A missing answer on an account never opts the person in.
interface PrivacySwitches {
  readonly hasLocation: boolean;
  readonly sharesUsage: boolean;
  readonly sharesErrors: boolean;
}

// Only a selection from the offline list can identify a place. Two cities can have the same name.
export interface CityChoice {
  readonly id: number;
  readonly label: string;
}

export interface PrivacyAnswers extends PrivacySwitches {
  readonly place?: CityChoice;
}

export interface PrivacyDraft extends PrivacyAnswers {
  readonly city: string;
}

export function privacyDraft(saved?: Partial<PrivacyAnswers>): PrivacyDraft {
  if (saved === undefined) {
    return { hasLocation: true, sharesUsage: true, sharesErrors: true, city: "" };
  }
  const switches = {
    hasLocation: saved.hasLocation === true,
    sharesUsage: saved.sharesUsage === true,
    sharesErrors: saved.sharesErrors === true,
  };
  if (!switches.hasLocation && saved.place) {
    return { ...switches, city: saved.place.label, place: saved.place };
  }
  return { ...switches, city: "" };
}

// A name being typed is a draft. Keep it out of the choice passed to account creation.
export function confirmPrivacy(draft: PrivacyDraft): PrivacyAnswers | undefined {
  const { hasLocation, sharesUsage, sharesErrors, city, place } = draft;
  const answers = { hasLocation, sharesUsage, sharesErrors };
  if (hasLocation || !city.trim()) {
    return answers;
  }
  if (!place || place.label !== city) {
    return undefined;
  }
  return { ...answers, place };
}
