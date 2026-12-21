# A dictionary for the spelling checks

`en_US.aff` and `en_US.dic` are a Hunspell dictionary of eight words, written for
`test/spelling.py` (T317) from scratch: they are not taken from any published dictionary. The
check's app finds them through `DICPATH`, so the test container needs no dictionary of its own.
Every word of the check's text is in it but the misspelled one.
