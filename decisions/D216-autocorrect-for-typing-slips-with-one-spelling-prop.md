---
id: D216
title: Text fields correct typing slips when the correction is near certain; one `spelling` prop; Apple's correction on macOS
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D221]
refines: [D211]
specs:
  - kit/docs/proposals/autocorrect.md
  - specs/13-app-framework.md
---

# D216: Autocorrect for typing slips, and one `spelling` prop

Our text fields correct a misspelled word by themselves only when it is a typing slip whose
correction is near certain, by a careful rule that leaves everything else to the red mark. A
field says what it does with spelling through one prop, `spelling`, with the values `off`,
`check` and `correct`. On macOS the correction is Apple's; on our OS and elsewhere it is ours.

**Status:** decided on 2026-12-21 by the owner, answering task T314 with "All five as
recommended", and on the fifth point: "CC BY-SA might be acceptable, but let's try permissive
first." It refines [D211](D211-the-mpl-spell-checker-ships-unchanged-for-now.md), which
settled the spell checker this builds on.

## Context

When spell checking in our fields was decided (D211), the owner asked: "Can we have autocorrect
support when we have high confidence?" and "On macOS, will it use our system or Apple's?" An
agent studied what the checker offers, what the major systems do, and measured candidate rules
on 1.7 million words of ordinary English and on German; the study, with its method and numbers,
is [kit/docs/proposals/autocorrect.md](../kit/docs/proposals/autocorrect.md).

The checker's own order of suggestions is not a measure of confidence, so a rule had to be built
and measured: it considers the words one edit away from what was typed, and corrects only when
the typed word is unknown both to the dictionary and to a large list of the language's words,
one candidate is far more frequent than any other and is a common word, and the first letter is
kept; names, capitals, digits, identifiers and words with an apostrophe are never touched, and
nothing is ever corrected into a slur or an obscenity.

## What was decided

The question had five points, each with the coordinator's recommendation first; the owner took
all five recommendations.

1. **The rule on our OS: the careful one.** Measured: it fixes about half of typing slips, with
   97% of its corrections right; it wrongly changes about 0.2 to 0.5 correct words per 10,000
   words of everyday English (1.3 in encyclopedic text) and about 0.4 in German. Not chosen: a
   bolder rule (56% of slips fixed, two to three times the wrong changes), and no autocorrect.
2. **macOS: Apple's correction**, with its bubble and the user's own system switch, as for
   cursors (D83). Not chosen: ours everywhere.
3. **Taking a correction back:** Backspace right after a correction restores what was typed;
   Undo does too; a small bubble under the word and Change Back in the menu. Not chosen: the
   Mac's own Backspace (it deletes the space, then shows the bubble), and no bubble.
4. **The word-frequency data: a permissive source first**, measured again with the same program
   before shipping. The owner: "CC BY-SA might be acceptable, but let's try permissive first."
   So the list under CC BY-SA that the measurement used is not ruled out, but it is not shipped
   unless a permissive list proves worse and the owner then says so (D122: the project is MIT).
5. **The prop: one, `spelling`, with `off`, `check` or `correct`.** `correct` is the default of
   `TextArea`, `check` of `TextInput`, `off` of search fields; a secure field is always `off`,
   whatever is passed. Not chosen: two booleans.

## Why

The owner gave no reasons beyond the answer. The reasons for each recommendation are the
coordinator's and the study's:

- A wrong correction costs more than a missed one: it changes what a person wrote without their
  act. Hence the careful rule, which leaves the mistakes of someone who does not know a word's
  spelling alone, since those are where corrections go wrong.
- On the Mac, people have their own switch, their learned words and a bubble they know; ours
  beside it would be a second, different behavior in one system (the reasoning of D83).
- A correction must be one key away from undone, at the moment it is noticed.
- One prop, because marking and correcting only make sense together and one of two booleans
  would have been on by default, against the rule that an absent boolean reads as false.

## What it costs, and what was accepted

- About one wrong change in 20,000 to 50,000 words of everyday prose remains, by measurement;
  more in text full of specialist terms.
- Half of typing slips are not fixed, and spelling mistakes proper mostly are not, on purpose.
- The rule needs data the image does not have today: a frequency list and a list of known words
  per language (about 1.5 MB compressed each), and a list of words never corrected into. A
  permissive source has to be found, its license read directly, and the measurement repeated on
  it; the one candidate's terms could not be read during the study.
- Only English and German were measured. Other languages need their own measurement before the
  rule is on for them.
- About 18 to 27 agent-days in six stages (the study's estimate), several as commits on our fork
  of the renderer. The mark and the bubble get a design round with the owner first. Learned
  words and the user's switches wait for the Settings app; the macOS side is checkable only in
  the macOS test machine.
- Until the rule exists, `correct` behaves as `check`.

## What the measurement gave (2026-12-21)

Point 4 asked for a permissive source to be measured before anything ships. It was (T343, first
stage; the note is [kit/docs/proposals/autocorrect-data.md](../kit/docs/proposals/autocorrect-data.md)):

- The source is Google Books Ngram, version 20200217, under CC BY 3.0, its terms read directly;
  counts over 1990 to 2019, for English and German.
- It is not worse than the list under CC BY-SA. With the same program, which first reproduced the
  study's own figures, it fixes as many or more real misspellings and wrongly changes fewer
  correct words (English web text: 0.19 per 10,000 words against 0.59; everyday German: 0.10
  against 0.33).
- Its one measured weakness: about two points fewer typing slips fixed in everyday prose
  (English 50.3% against 52.6%), because conversational words rank low in books, and nothing
  after 2019 is in it.

So by the terms of point 4 the permissive list ships and the list under CC BY-SA does not; there
was no figure to bring back to the owner. It costs one attribution line in the credits.

## The common slips (2026-12-23)

The rule leaves alone every word the list knows, which keeps names, brands and slang. It also kept
the misspellings frequent in print: "teh" stayed "teh". The owner was shown three forms of the rule
in the canvas, on task T343: the rule as measured; that rule with the common slips; and that rule
with any common typo. The coordinator recommended the second, and the owner chose it: "Correcting
wifi into wife is never acceptable. So I wouldn't do common typos. Common slips sure. Ideally we
would have an AI model so that we can understand context and correct with the sentence and not at
the word level."

- A known word outside the 20,000 most frequent is now corrected too, but only by swapping two
  neighbouring letters, or by dropping or doubling one of a pair, and only into one of the 1,000
  most frequent words: "teh", "untill", "adress". Every other known word stays as typed.
- What it costs, measured in English for each 10,000 words of correct text: 0.42 wrong changes in
  news against 0.41, and 1.55 on the web against 1.47. The form not chosen had 0.87 and 2.36, and
  is the one that turned "wifi" into "wife".
- Correcting by the sentence, with a model, is an idea of the owner's for later. Nothing is decided
  or built for it.

## Links

- The study: [kit/docs/proposals/autocorrect.md](../kit/docs/proposals/autocorrect.md).
- Tasks: T314 (the study and the choice), T317 (spell checking in our fields, with the prop),
  and T343 (the data, then the rule).
- [D211](D211-the-mpl-spell-checker-ships-unchanged-for-now.md), [D83](D083-cursors-are-vector-drawings-the-compositor-draws.md), D122 (license).
