// What a search gives to save is what an account takes as its place (T2962, T2959): checked by the compiler
// (tsconfig.json), with nothing to run.
import type { City, CityPlace } from "../src/cityList.ts";
import type { AccountPlace } from "../src/firstAccountOperation.ts";

type IsSame<A, B> = [A] extends [B] ? ([B] extends [A] ? (keyof A extends keyof B ? (keyof B extends keyof A ? true : false) : false) : false) : false;

export const isSamePlace: IsSame<CityPlace, AccountPlace> = true;
export const saved = (city: City): AccountPlace => city.place;
