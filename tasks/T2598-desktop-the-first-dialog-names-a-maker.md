---
id: T2598
title: Desktop: the first dialog names a maker as confirmed only when the maker is
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T14:08Z
parent: T2540
---

## Goal

The dialog of an app's first start says "Publisher confirmed" for games such as Minecraft, War Thunder and Genshin. But their packages are made by our store, Flatport, and not by the games' makers. The sentence tells the person something that is not so.

Decided by the lead coordinator, 2026-12-29: never show "Publisher confirmed" unless the maker of the app verified it. For Flatport's own packages the dialog says "Packaged by Flatport". The switches start on as before, since Flatport checks and signs these packages (D443).

First step: the sentence without a name goes. The dialog already says where the app comes from. Second step: the new sentence, with a word from the apps' service.

## Done when

- [x] The first dialog says "Published by NAME, confirmed" only where the maker itself was confirmed by name, and never "Publisher confirmed" alone
- [x] A package that Flatport made says "Packaged by Flatport", once the apps' service tells the two apart; the switches start as before (D443)
- [x] A screen reader hears the same words, in all eight languages, and a check is seen red with the old sentence

## Log

- 2026-12-29T11:23Z assigned: t2598-maker-words
- 2026-12-29T11:23Z The store's coordinator: none of its 85 apps is marked as verified by its maker today, and the standard mark for it (flathub::verification::verified) is free for the day one is.
  - So the apps' service can tell the two apart from that mark, with no key of our own. The base is asked for one optional word; then the dialog says 'Packaged by Flatport'.
- 2026-12-29T11:24Z The base adds an optional word, is_packaged_by_source, for image 27. The dialog reads it from now on, so both steps are one piece: 'Packaged by Flatport' where it is true, no sentence about the maker where it is not known.
- 2026-12-29T11:26Z Both steps made on kit/t2598-maker-words (the second on the coordinator's word: is_packaged_by_source). Plain Node tests of the readers pass; hosted jobs for both processors started.
- 2026-12-29T12:38Z Done on kit/t2598-maker-words, head ae2c018da8, both steps. Clean part 72/0 on arm64 (gh-52517990954) and, one redundant condition earlier, on x86_64 (gh-52512171473); each new shown and heard check seen red (last: gh-52520864274). Not landed; no real service sends is_packaged_by_source yet.
- 2026-12-29T12:41Z Read by the coordinator and joined to the 72nd build (kit/t2598-maker-words, ae2c018da8).
  - The question of the first start says no more that a publisher is confirmed. Where the base says that the source made the package, it says who packaged it. Each fault put back was seen red.
  - The base's field comes with image 27; until then the line reads as before, with the source's name alone. The new translations are drafts.
- 2026-12-29T12:41Z assigned: kit-coordinator
- 2026-12-29T12:47Z The base's field comes with image 28, not 27 (os, 2026-12-29). Until then the card shows the source's name alone.
- 2026-12-29T14:08Z checked: The first dialog says "Published by NAME, confirmed" only where the maker itself was confirmed by name, and never "Publisher confirmed" alone
- 2026-12-29T14:08Z checked: A package that Flatport made says "Packaged by Flatport", once the apps' service tells the two apart; the switches start as before (D443)
- 2026-12-29T14:08Z checked: A screen reader hears the same words, in all eight languages, and a check is seen red with the old sentence
- 2026-12-29T14:08Z done

## Result

On main with the 72nd desktop build (5d1470103d). The first question about an app says who made it and whether that is confirmed. Which packages the store made itself is told by image 28.
