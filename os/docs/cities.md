# The list of towns

A person who keeps location services off picks a town ([D467](../../decisions/D467-finding-where-the-computer-is.md)). Settings and the setup read one file, so that no typed letter leaves the computer: `/usr/share/rouge-cities/cities.tsv`, from `rouge/cities.bst`. TEST/dev image only for now.

## The form

UTF-8 text, a tab between fields, a new line at the end of every line. Nothing is quoted or escaped.

The first line is `#rouge-cities`, the version of the form (`1`), the date of the data, and the names of the columns. A reader takes no other version.

| Column | What it holds |
| --- | --- |
| `number` | above 0, below 2^53: what type `Place` of the account service calls `city` |
| `name` | the English name |
| `de` `fr` `es` `pt` `it` `zh` `ko` | the name in that language ([D262](../../decisions/D262-the-languages-of-the-first-release.md); `pt` is Brazil's where there is one, `zh` in simplified characters); empty when it is `name` |
| `local` | the name in the first language of the country, to search by; empty when another column says it |
| `country` | two letters; the reader names it with ICU (`Intl.DisplayNames`), which the image has in every language |
| `region` | the first division of the country, in English; may be empty |
| `latitude` `longitude` | two decimals |
| `zone` | the name in the tz database; empty when not sure |
| `population` | may be 0 |

Lines are sorted by population, most first, so the first matches of a search are the ones to show. Every name passes the rule of type `Place`.

**Search** is by the start of any name column. Both sides are folded the same way: lower case, NFD, combining marks (category Mn) dropped, then `ł ø đ ’` to `l o d '`.

**The zone** goes from a town to a zone and never the other way: a zone says nothing about the town. An empty zone is not guessed.

## Size and speed (2026-12-31, 64,820 towns)

The file is 5.3 MB, 2.3 MB as gzip, 1.4 MB as xz (in the repository).

| Reading and searching | Mac (Apple Silicon) | build machine on it (aarch64) |
| --- | --- | --- |
| Node: read and split | 33 ms | 40 ms |
| Node: fold every name once | 26 ms | 35 ms |
| Node: a search, first 20 matches (mean of ten) / the whole list | 0.7 / 0.9 ms | 0.8 / 1.0 ms |
| Node: heap for the rows, and for the folded names | 25 and 8 MB | 35 and 8 MB |
| Rust: read and split; a search of the whole list | 18 ms; 0.4 ms | 15 ms; 0.4 ms |

The Rust trial folds case only (the standard library has no NFD); its whole process stayed under 40 MB. Read the file when the field is first used, not at start.

## Where it comes from

[GeoNames](https://www.geonames.org), CC BY 4.0: its towns of more than 5,000 people and seats of an administration (`cities5000`), with its alternate names, region names and countries. Sections of towns and places no longer lived in are left out. Chinese names in traditional characters are made simplified with Unicode's Unihan 17.0.0. The licence and what was changed are in `/usr/share/licenses/rouge-cities/`.

GeoNames publishes each file anew every day under one address, so the list is made by `os/tools/cities-make` and kept, compressed, in `os/files/cities/`. `cities.tsv.inputs` there has the date and the sha256 of every file that was read. The same files give the same list.

`zones-unsure.txt` names the towns whose zone is left empty: GeoNames's zone against the boundaries of [timezone-boundary-builder](https://github.com/evansiroky/timezone-boundary-builder) 2026f, where they give another clock, or where two zones with different clocks claim the place (most of Xinjiang).

## Bringing it up to date

1. In a new empty folder, download `cities5000.zip`, `alternateNamesV2.zip`, `admin1CodesASCII.txt` and `countryInfo.txt` from `https://download.geonames.org/export/dump/`, and Unicode's `Unihan.zip`.
2. `python3 -I os/tools/cities-make FOLDER DATE os/files/cities/cities.tsv.xz`. It stops if a number now stands for a place more than 50 km from where it did: **a number is never given to another town**. A number that is gone stays gone; a person's saved place keeps its name and coordinates.
3. `python3 -I os/files/cities/check os/files/cities/cities.tsv.xz`, and commit both files.

The zones of new towns are GeoNames's and are not compared again unless `zones-unsure.txt` is made again.
