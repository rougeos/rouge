---
id: D221
title: Three sets of data under Creative Commons Attribution licences go in the repository, each with a notice; the product will show the notices
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D122, D216]
specs:
  - kit/docs/proposals/autocorrect.md
  - specs/13-app-framework.md
---

# D221: Attribution-licensed data, with notices

Three sets of data that are not under the MIT license go in the repository: two that ship with the framework and one used only by a test. Each folder that holds them carries a `NOTICE` file. The product will have a page that shows all such notices.

**Status:** decided on 2026-12-22 by the owner, answering task T343. It refines [D122](D122-mit-license.md) (the license is MIT, for now) and serves [D216](D216-autocorrect-for-typing-slips-with-one-spelling-prop.md) (text fields correct typing slips).

## Context

D216 decided that a text field corrects a typing slip by itself when the correction is near certain. The rule needs to know how common each word is, and it needs a list of words it must never correct into. Measuring how often it changes a word wrongly needs a large body of ordinary sentences that the word lists were not made from.

None of that can be written by us: it is data about how people use a language. Every source that was found comes with a license of its own.

Until this decision, every file in the repository was under MIT. D122 set that "for now" and left code under other licenses out. A dependency under MPL-2.0 was accepted as a dependency in [D211](D211-the-mpl-spell-checker-ships-unchanged-for-now.md), but its files are not in the repository. These are the first files here that are not MIT.

## The data

Shipped with the framework, about 1.4 MB:

- **Word frequency lists for English and German**, made from the Google Books Ngram counts, under Creative Commons Attribution 3.0 Unported. We lower-cased the words, summed their counts over thirty years, and cut the lists.
- **A list of words the rule never corrects into** (obscenities), from a public list by Shutterstock, under Creative Commons Attribution 4.0 International. We kept the single words.

Test data, never shipped, about 0.7 MB:

- **16,000 sentences a language from Tatoeba**, unchanged and kept with their ids so that each author can be found, under Creative Commons Attribution 2.0 France.

All three licenses ask for attribution and a statement of changes. None is share-alike: none asks that our own code or other files take its terms.

## Options considered

The coordinator put three to the owner:

1. Yes to all three, with the notices as written.
2. Yes to the shipped lists, and no to the Tatoeba sentences in the repository: the check would fetch them at run time, or measure on our own documents only.
3. Not yet: the owner reads the notices and the licenses first.

Without the lists there is no rule. Without the test sentences the rule still works, and one accuracy check measures on our own documents only.

## The decision

Option 1. The owner: "Yes to all three, with the notices as written; We'll have a page in the settings, or about or something with all the notices."

So:

- The three sets of data are in the repository, in the autocorrect crate's `data/` folder and its `tests/data/` folder.
- Each folder's `NOTICE` says that its files are not under the repository's MIT license, and gives the source, the license and the changes made, file by file.
- The product gets a page, in Settings or an About screen, that shows every such notice. Where it lives is not decided.

## Why

The owner gave no reason beyond the answer.

The coordinator leaned to option 1 when it asked. What the question said in its favor: the licenses need a notice naming the source and what we changed, and none is share-alike; each folder already carried its notice; and without the lists there is no rule.

One reason was the coordinator's own and was not put to the owner: a check that fetches its sentences when it runs would depend on an outside service and on a file that can change, where every other input of the build is pinned.

## What it costs, and what is accepted

- The repository is no longer MIT in every file. Someone who reuses it must read the two `NOTICE` files; everything outside those folders is MIT as before.
- Shipping the two lists obliges us to show their attribution to users. Until the notices page exists, the attribution is in the source only. The page is owed before a release.
- A new set of data under another license is a new question for the owner each time. This decision covers these three sets and no others, and says nothing about code.
- 2.1 MB of compressed data in the repository.

## Links

- Task T343 (the rule and its data), task T372 (the Settings design, where the notices page is noted).
- `kit/crates/autocorrect/data/NOTICE`, `kit/crates/autocorrect/tests/data/NOTICE` (they arrive on `main` with T343).
- [D122](D122-mit-license.md), [D211](D211-the-mpl-spell-checker-ships-unchanged-for-now.md), [D216](D216-autocorrect-for-typing-slips-with-one-spelling-prop.md).
