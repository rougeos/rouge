---
id: T2948
title: Places: one offline list of cities for the setup and Settings
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T02:30Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2945
---

## Goal

Who keeps location services off can pick a city instead (D467). The setup and Settings need the same list for it, on the computer, so that no typed letter is sent anywhere.

Each city has a number of its own, its region and country (there are many Springfields), its names in the languages of the first release, and rough coordinates. The time zone says nothing about the city: San Francisco and Los Angeles share one.

## Choice

Which country should our list of cities show for places that two countries claim?

Somebody who turns location services off can choose their city from a list instead, for example for the weather. The list is on the computer and has about 65,000 places. Each is shown with its region and its country, such as "Portland, Oregon, United States".

For most places that is a plain fact. For a few it is a dispute between countries, and whatever we show, somebody will object. The list comes from GeoNames, a public collection that we may use freely if we name it. It has already chosen:

Yalta and the rest of Crimea are shown under Ukraine. Jerusalem and the towns of the Golan Heights are shown under Israel. Taiwan, Kosovo, the Palestinian Territories and Western Sahara are each shown as if they were a country. Kashmir is divided between India and Pakistan as it is governed today. Northern Cyprus is shown under Cyprus.

(1) We take the list as it is. We decide nothing ourselves, and can say where it comes from when somebody asks. It is the least work, also at each update.
(2) We leave the country away for the disputed places, and show only the city and its region: "Yalta, Crimea". Nobody reads a claim that they reject. But we would have to decide which places count as disputed, and keep that list ourselves.
(3) We choose for each place. We would have to give reasons for each, and look at them again when something changes.

I would choose answer 1. This is a list for picking a city, and a well-known source is easier to stand behind than a view of our own. If it causes trouble later, answer 2 can still be added. One thing I have not looked into: a few countries have laws on how such places are named, so this should be looked at again before we sell there. The list goes into our test versions as it is, so nothing waits for you; the answer has to be there before we ship to others.

1. Take the list as it is
2. Leave the country away for disputed places
3. Choose for each place

Lean: 1

## Done when

- [x] A pinned list is in the image, with its license and where it comes from
- [x] Its size and the time of a search are measured, and Apps has the form of a line
- [x] A city of each first-release language is found by its local name

## Log

- 2026-12-31T12:49Z started
- 2026-12-31T12:56Z Compared sources: GeoNames recommended (no unchanging address, so a filtered file made by our script); list and check built locally, Chinese names turned into simplified characters. Now adding a time zone to each line (asked by Apps).
- 2026-12-31T12:58Z Form of a line is written for Apps (build/t2948/form.md): 16 tab-separated fields, with a time zone left empty where two sources disagree (206 of 64,820).
- 2026-12-31T13:01Z Committed on base/city-list (local): the list and its element, which builds on this machine; a city of each of the eight languages is found by its local name; a search takes about 1 ms. For the coordinator: reading of the diff, and the owner's word on the CC BY 4.0 licence.
- 2026-12-31T13:01Z checked: A pinned list is in the image, with its license and where it comes from
- 2026-12-31T13:01Z checked: Its size and the time of a search are measured, and Apps has the form of a line
- 2026-12-31T13:01Z checked: A city of each first-release language is found by its local name
- 2026-12-31T13:01Z unchecked: A pinned list is in the image, with its license and where it comes from
- 2026-12-31T13:01Z Not yet in a built image: the element is in the TEST image's stack and builds alone; the first item is checked again when an image holds it.
- 2026-12-31T13:06Z asked: Which country should our list of cities show for places that two countries claim? Somebody who turns location services off can choose their city from a list instead, for example for the weather. The list is on the computer and has about 65,000 places. Each is shown with its region and its country, such as "Portland, Oregon, United States". For most places that is a plain fact. For a few it is a dispute between countries, and whatever we show, somebody will object. The list comes from GeoNames, a public collection that we may use freely if we name it. It has already chosen: Yalta and the rest of Crimea are shown under Ukraine. Jerusalem and the towns of the Golan Heights are shown under Israel. Taiwan, Kosovo, the Palestinian Territories and Western Sahara are each shown as if they were a country. Kashmir is divided between India and Pakistan as it is governed today. Northern Cyprus is shown under Cyprus. (1) We take the list as it is. We decide nothing ourselves, and can say where it comes from when somebody asks. It is the least work, also at each update. (2) We leave the country away for the disputed places, and show only the city and its region: "Yalta, Crimea". Nobody reads a claim that they reject. But we would have to decide which places count as disputed, and keep that list ourselves. It is about a day of work. (3) We choose for each place. We would have to give reasons for each, and look at them again when something changes. I would choose answer 1. This is a list for picking a city, and a well-known source is easier to stand behind than a view of our own. If it causes trouble later, answer 2 can still be added. One thing I have not looked into: a few countries have laws on how such places are named, so this should be looked at again before we sell there. The list goes into our test versions as it is, so nothing waits for you; the answer has to be there before we ship to others. (1: Take the list as it is; 2: Leave the country away for disputed places; 3: Choose for each place)
- 2026-12-31T13:06Z Built and read by the coordinator (base/city-list, 458546079a, on the coordinator's Mac): 64,820 places, 5.3 MB on the disk, a search takes about a thousandth of a second. It goes into image 37, in the test version.
  - Its form is settled with Kit and Apps. The owner is asked how disputed places are shown; nothing waits for that.
- 2026-12-31T13:06Z reworded: Which country should our list of cities show for places that two countries claim? Somebody who turns location services off can choose their city from a list instead, for example for the weather. The list is on the computer and has about 65,000 places. Each is shown with its region and its country, such as "Portland, Oregon, United States". For most places that is a plain fact. For a few it is a dispute between countries, and whatever we show, somebody will object. The list comes from GeoNames, a public collection that we may use freely if we name it. It has already chosen: Yalta and the rest of Crimea are shown under Ukraine. Jerusalem and the towns of the Golan Heights are shown under Israel. Taiwan, Kosovo, the Palestinian Territories and Western Sahara are each shown as if they were a country. Kashmir is divided between India and Pakistan as it is governed today. Northern Cyprus is shown under Cyprus. (1) We take the list as it is. We decide nothing ourselves, and can say where it comes from when somebody asks. It is the least work, also at each update. (2) We leave the country away for the disputed places, and show only the city and its region: "Yalta, Crimea". Nobody reads a claim that they reject. But we would have to decide which places count as disputed, and keep that list ourselves. (3) We choose for each place. We would have to give reasons for each, and look at them again when something changes. I would choose answer 1. This is a list for picking a city, and a well-known source is easier to stand behind than a view of our own. If it causes trouble later, answer 2 can still be added. One thing I have not looked into: a few countries have laws on how such places are named, so this should be looked at again before we sell there. The list goes into our test versions as it is, so nothing waits for you; the answer has to be there before we ship to others. (1: Take the list as it is; 2: Leave the country away for disputed places; 3: Choose for each place)
- 2027-01-01T02:30Z checked: A pinned list is in the image, with its license and where it comes from
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
