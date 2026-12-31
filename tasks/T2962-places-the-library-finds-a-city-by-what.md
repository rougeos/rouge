---
id: T2962
title: Places: the library finds a city by what is typed, for setup and Settings
status: in-progress
owner: t2962-city-search
area: kit
created: 2026-12-31
updated: 2026-12-31T13:27Z
parent: T2948
---

## Goal

Who keeps location services off can type a city instead. Setup and Settings both need the same search for it, in the list that the system carries (T2948): about 65,000 cities, with their names in the languages of the first release. No letter that is typed leaves the computer.

One reader in the library serves both, so that a city is found and named the same way in each. Which zone a city has comes with it; what is done with that is the apps'.

## Done when

- [ ] Typing the start of a city's name, in any of its languages and with or without accents, finds it, the largest first. A saved city is found again by its number.
- [ ] Each result has the name in the app's language, the region and the country, enough to tell two Springfields apart, and exactly what the account keeps as the place.
- [ ] A list that is missing or cannot be read is told apart from no match. Typing stays smooth: times and memory are measured and written down.
- [ ] Apps has the names and a stand-in with a small list.

## Log

- 2026-12-31T13:00Z assigned: t2962-city-search
- 2026-12-31T13:01Z started
- 2026-12-31T13:01Z Names for Apps, in @rouge-kit/system. Start on these; a change is logged here at once.
  - `useCitySearch(typed)` -> `{ kind: 'idle' }` (nothing typed) | `{ kind: 'unknown' }` | `{ kind: 'noList', why }` | `{ kind: 'value', cities, hasMore, isOutdated }`. isOutdated: the cities answer an earlier text, the new answer is on its way.
  - `useCity(number | undefined)` -> `{ kind: 'idle' }` | `{ kind: 'unknown' }` | `{ kind: 'noList', why }` | `{ kind: 'notInList' }` | `{ kind: 'city', city }`. For anything but 'city', keep and show the saved name.
  - `why` (type CityListFault) = 'missing' | 'version' | 'broken'.
  - `City` = { number, name (app's language), region (English, may be ''), country (two letters), countryName (app's language), zone: string | undefined, place }.
  - `place` (type CityPlace) = { city, name, latitude, longitude }: save exactly this; it has AccountPlace's shape.
  - At most 24 cities (CITIES_AT_MOST), largest first; hasMore says there are more. A second part narrows: 'Springfield Illinois', 'Springfield, US'.
  - In @rouge-kit/system/testing: `startFakeCities()` -> { stop } (the hooks read a small made list), and `fakeCities` (City values for canvas fakes).
- 2026-12-31T13:06Z Code, tests (red 14 of 14 first), README, change note and stand-in are on kit/t2962-city-search. A later word of a name counts too ('Francisco'). Chosen: JavaScript, not kit-core: reading takes about 0.17 s on the Mac with no turn over 8 ms, a search 0.2 to 5 ms. Names as logged; no change. Next: figures on hosted arm64 and x86_64, then the whole run.
- 2026-12-31T13:27Z Figures, made list of 6.4 MB (the real one is 5.3 MB), hosted arm64 / x86_64, at e0d742681:
  - first search, the file read and made ready: 0.43 / 0.48 s (on one processor 0.51 / 0.56 s), in turns;
  - each later search: 0.2 to 7 ms median; one letter 0.2 to 0.4 ms;
  - longest stretch with nothing else running: 4 to 5 ms, but once in a process about 13 to 15 ms, when the system's country names are first asked for (one call of ICU);
  - memory while held: 13 MB (heap 1, buffers 12); all of the buffers go after letting go, and eight loads in a row do not grow the process.
