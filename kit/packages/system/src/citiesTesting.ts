// A stand-in for the system's list of cities (T2962), for tests and canvas entries: a small made list in the
// system's form. Its numbers, places and figures are made for the purpose.
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readCitiesFrom } from "./cities.ts";
import type { City } from "./cityList.ts";

//
// The list.
//

export const FAKE_CITY_HEADER = "#rouge-cities\t1\t2026-12-31\tnumber\tname\tde\tfr\tes\tpt\tit\tzh\tko\tlocal\tcountry\tregion\tlatitude\tlongitude\tzone\tpopulation";

// number | name | de | fr | es | pt | it | zh | ko | local | country | region | latitude | longitude | zone | population
const LINES = [
  "900001|Shanghai||||Xangai||上海|상하이||CN|Shanghai|31.22|121.46|Asia/Shanghai|24000000",
  "900002|Seoul|||Seúl|Seul|Seul|首尔|서울||KR|Seoul|37.57|126.98|Asia/Seoul|10000000",
  "900020|Saint Petersburg|Sankt Petersburg|Saint-Pétersbourg||||||Санкт-Петербург|RU|St. Petersburg|59.94|30.31|Europe/Moscow|9000000",
  "900003|New York City||||Nova Iorque||纽约|뉴욕|New York|US|New York|40.71|-74.01|America/New_York|8800000",
  "900004|Ürümqi||||Urumqi||乌鲁木齐市|우루무치 시|乌鲁木齐|CN|Xinjiang|43.80|87.60||4000000",
  "900005|Santa Cruz de la Sierra||||||||Santa Cruz|BO|Santa Cruz|-17.79|-63.18|America/La_Paz|1900000",
  "900006|N’Djamena||N’Djaména|||||||TD|N'Djamena|12.11|15.04|Africa/Ndjamena|1600000",
  "900007|Munich|München||Múnich|Munique|Monaco di Baviera|慕尼黑|뮌헨||DE|Bavaria|48.14|11.58|Europe/Berlin|1500000",
  "900021|Cologne|Köln|||||科隆|쾰른||DE|North Rhine-Westphalia|50.93|6.95|Europe/Berlin|1140000",
  "900008|Đà Nẵng||||||岘港市|다낭||VN|Da Nang|16.07|108.21|Asia/Ho_Chi_Minh|1100000",
  "900009|San Francisco||||São Francisco||旧金山|샌프란시스코||US|California|37.77|-122.42|America/Los_Angeles|827000",
  "900010|Łódź|Lodz||||||||PL|Łódź Voivodeship|51.75|19.47|Europe/Warsaw|670000",
  "900022|Washington D.C.|Washington||||||||US|District of Columbia|38.90|-77.04|America/New_York|690000",
  "900023|Zürich||Zurich||||苏黎世|||CH|Zurich|47.37|8.55|Europe/Zurich|420000",
  "900011|Santa Cruz de Tenerife||||||||Santa Cruz|ES|Canary Islands|28.47|-16.25|Atlantic/Canary|200000",
  "900012|Springfield||||||斯普林菲尔德|||US|Missouri|37.22|-93.30|America/Chicago|170000",
  "900013|Springfield|||||||||US|Massachusetts|42.10|-72.59|America/New_York|155000",
  "900014|Springfield|||||||||US|Illinois|39.80|-89.64|America/Chicago|116000",
  "900024|St. Petersburg|Saint Petersburg||||||||US|Florida|27.77|-82.68|America/New_York|260000",
  "900025|Winston-Salem|||||||||US|North Carolina|36.10|-80.24|America/New_York|240000",
  "900026|Aix-en-Provence|||||||||FR|Provence-Alpes-Côte d'Azur|43.53|5.45|Europe/Paris|145000",
  "900027|Cambridge|||||||||GB|England|52.20|0.12|Europe/London|130000",
  "900028|Gießen|||||||||DE|Hesse|50.59|8.67|Europe/Berlin|80000",
  "900015|Tromsø|Tromsö||||||||NO|Troms|69.65|18.96|Europe/Oslo|70000",
  "900016|Santa Cruz|||||||||US|California|36.97|-122.03|America/Los_Angeles|62000",
  "900017|York|||||||||GB|England|53.96|-1.08|Europe/London|60000",
  "900029|L'Aquila||L’Aquila|||||||IT|Abruzzo|42.35|13.40|Europe/Rome|47000",
  "900030|Stratford-upon-Avon|||||||||GB|England|52.19|-1.71|Europe/London|27000",
  "900018|New York Mills|||||||||US|New York|43.11|-75.29|America/New_York|3000",
  "900019|Saint-Denis|||||||||FR|Île-de-France|48.94|2.36|Europe/Paris|0",
];

/** The list's text, header first. */
export const FAKE_CITY_LIST = [FAKE_CITY_HEADER, ...LINES.map((line) => line.replaceAll("|", "\t"))].join("\n") + "\n";

//
// Values.
//

/** A few results as a search gives them, in English, for a canvas entry's fake controller. */
export const fakeCities: readonly City[] = [
  {
    number: 900009, name: "San Francisco", region: "California", country: "US", countryName: "United States", zone: "America/Los_Angeles",
    place: { city: 900009, name: "San Francisco", latitude: 37.77, longitude: -122.42 },
  },
  {
    number: 900012, name: "Springfield", region: "Missouri", country: "US", countryName: "United States", zone: "America/Chicago",
    place: { city: 900012, name: "Springfield", latitude: 37.22, longitude: -93.3 },
  },
  {
    number: 900014, name: "Springfield", region: "Illinois", country: "US", countryName: "United States", zone: "America/Chicago",
    place: { city: 900014, name: "Springfield", latitude: 39.8, longitude: -89.64 },
  },
  {
    number: 900004, name: "Ürümqi", region: "Xinjiang", country: "CN", countryName: "China", zone: undefined,
    place: { city: 900004, name: "Ürümqi", latitude: 43.8, longitude: 87.6 },
  },
];

//
// The stand-in.
//

export interface FakeCitiesOptions {
  /** The file's content. `null`: there is no file. */
  readonly list?: string | Uint8Array | null;
  /** How long a list that nobody uses is kept, in milliseconds. */
  readonly keepFor?: number;
}

export interface FakeCities {
  /** The list's file, to change it under a test. */
  readonly path: string;
  readonly stop: () => void;
}

/** Until `stop`, `useCitySearch` and `useCity` in this process read a list of the test's own. */
export function startFakeCities({ list = FAKE_CITY_LIST, keepFor }: FakeCitiesOptions = {}): FakeCities {
  const folder = mkdtempSync(join(tmpdir(), "kit-cities-"));
  const path = join(folder, "cities.tsv");
  if (list !== null) writeFileSync(path, list);
  const restore = readCitiesFrom(path, keepFor);
  return {
    path,
    stop: () => {
      restore();
      rmSync(folder, { recursive: true, force: true });
    },
  };
}
