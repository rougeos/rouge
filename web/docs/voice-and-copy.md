# Voice & Copywriting Standard (`web/`)

The owner, 2026-12-26: *"One thing about Olo, it's way too claudish in the writing. I want human level copywriter writing. Not slop."*

Every headline, paragraph, User Guide chapter, landing page, and public RFD in `web/` must pass this bar before review.

## How we write

1. **Concrete over abstract.** Name the exact thing that happens, not the adjective you want the reader to feel.
   - *Avoid:* "A personal computer should feel calm, fast, and predictable every time you open the lid."
   - *Prefer:* "Close the lid, put it in your bag, open it the next morning. Your windows are still there and your battery barely moved."
2. **Short, direct, human rhythm.** Vary sentence length naturally. Read every paragraph out loud; if it sounds like a press release or a generic AI summary, rewrite it.
3. **Explain plainly, never sell in docs.** In `/guide` and `/rfds`, help the reader understand how the system works and what the tradeoffs are. Drop hype completely.
4. **Trust the reader.** State the fact, the constraint, or the exact behavior and stop. Do not over-explain why it is impressive.
5. **Respect the product's honesty.** Say plainly what works today and what is still in progress without sounding apologetic or defensive.
6. **Witty, Apple-style section taglines on marketing pages.** The owner, 2026-12-26: *"Also, let's try to make the section taglines funny. Apple is so good at finding cool play on words in their copywriting."*
   - On marketing pages (`/`, `/cosmos`, `/for/...`), aim for short, clever section taglines (2 to 6 words) with a real double meaning or dry turn of phrase tied directly to the feature.
   - Keep the wit dry and sharp — never forced puns, exclamation-point cheese, or dad jokes.
   - Examples of the right register (illustration only): *"Sleep on it."* (laptop power), *"Nothing up its sleeve."* (no hidden background apps), *"Apps know their place."* (sandboxing), *"Pull the plug. Nothing breaks."* (power-cut-safe updates), *"Three folders. Zero archaeology."* (home layout).
   - Keep `/guide` and `/rfds` clear and direct; a light dry touch is fine, but clarity always wins in documentation.
7. **Tell stories about value to the person — never feature checklists or jargon (owner, 2026-12-27, `T1657`).**
   - Lead with the human moment and value proposition, not the technical machinery behind it. Keep BuildStream, btrfs, bootc, layerkeep, Wayland, and MCP details inside `/rfds` and `/for/developers`.
   - Within every marketing section, walk the reader through a real moment in their day instead of stacking a dry list of capabilities.
8. **Allude rather than name `macOS`, and never call another company's product bad (owner, 2026-12-27, `T1657`, and OS `#12454`).**
   - In marketing prose, allude to classic desktop ergonomics (a global menu bar, a calm dock, instant controls, familiar shortcuts) instead of naming `macOS` directly (factual download tabs for cross-platform apps like Cosmos are the only exception).
   - Sell Rouge positively on its own clarity and craft; never trash-talk another company's OS or product.

## Banned AI writing tics (fail review on sight)

- **"Not just X — it's Y"** / **"Not X. Y."** / **"It isn't X; it's Y."** contrast crutches.
- **"Instead of X, Y"** formulaic paragraph openers.
- **Adjective triplets** ("calm, fast, and predictable"; "clean, modern, and intuitive"; "safe, simple, and private").
- **Hollow startup/LLM buzzwords:** *built from the ground up*, *designed from day one*, *seamless*, *effortless*, *delightful*, *supercharge*, *unlock*, *elevate*, *game-changer*, *reimagine*, *empowers*, *peace of mind*, *zero drama*, *pure craft*.
- **Formulaic marketing openers:** *"Meet [Name]"*, *"Say goodbye to..."*, *"Tired of...?"*, *"In a world where..."*, *"Built around one simple idea..."*
- **Em-dash addiction:** Use em-dashes sparingly. If a paragraph has two or more, rewrite with periods, commas, or parentheses.
- **Over-symmetrical list bloat:** Do not force every card or bullet to follow the identical `[Bold Phrase] — [14-word explanation]` template when plain prose reads better.

## Self-check before pushing any copy

Read your text top to bottom and ask:
- Would a sharp human editor at a top software company or publication leave this sentence untouched?
- Can I cut 20% of the words and make it clearer?
- Does any line sound like an LLM summarizing a spec? If yes, rewrite it from scratch in plain speech.
