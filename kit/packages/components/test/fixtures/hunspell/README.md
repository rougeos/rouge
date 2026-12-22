# A dictionary for the spelling checks

`en_US.aff` and `en_US.dic` are a Hunspell dictionary of nine words, written for
`test/spelling.py` (T317) and `test/autocorrect.py` (T343) from scratch: they are not taken from
any published dictionary. The checks' apps find them through `DICPATH`, so the test container
needs no dictionary of its own. Every right word of the checks' text is in it; the misspelled
ones ("wrnog", "becasue", "teh") are not.
