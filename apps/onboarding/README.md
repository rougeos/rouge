# Onboarding

The computer entry in `src/main.tsx` runs only when the session sets
`ROUGE_SETUP=computer` ([startup contract](../../os/docs/setup.md)).
It asks the account service whether the computer is new and draws on the
main display. The image still uses its stand-in. The program currently
stops on Wi-Fi, before time zone, Privacy, account creation or sign-in.

Welcome starts from two unanswered [computer settings](../../os/docs/computer-answers.md).
A saved language or keyboard wins over the installer's suggestions.
Setup keeps edits in memory and sends the language first. A missing
reply leaves the draft open. On Continue, setup checks both the saved and
active values again before it proceeds. A restart with just one saved
choice resumes on Language and keyboard. With both confirmed it resumes
on Wi-Fi. A real confirmation on a shell surface needs Kit T2956. Live
language switching needs T2957.

The canvas examples use local drafts and generated networks. They do
not create an account, save preferences, join a network or send reports.
The Privacy example is separate from the computer entry.

Only a new form starts with all three switches on
([D576](../../decisions/D576-first-setup-privacy.md)). When restoring
an account, pass its saved answers, or an empty object if none are present.
Each missing answer stays off. Text in the optional city field stays in
the draft until the person selects a place from the offline list. The
canvas has one example selection and no city lookup.

The five pictures in `wallpapers/` come from the
[approved gradients](../../kit/apps/prototypes/materials/wallpaper-tint.ts)
at `57992a692b`. Each lossless WebP samples the gradient at pixel centers
across 3888 × 2448 pixels. The adjacent `.webp.json` file gives the accent
for Match Wallpaper (T2949). These files still need the signed-in setup
program and an installation location.

Run `node --test apps/onboarding/test/*.test.mjs` from the repository root
to check drafts, restored choices, confirmation and Wi-Fi. Build the bundle
with `tools/yarn workspace @rouge-apps/onboarding build`.
