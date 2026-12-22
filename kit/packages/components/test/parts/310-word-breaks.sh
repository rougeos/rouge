# A double-click on a Japanese word selects the word the system's dictionaries (ICU) find, not one
# ideograph (T042). UNJUDGED without libicuuc. Its failing form is argued, not seen (word_breaks.py).
part word-breaks 3
run() { timeout 300 python3 packages/components/test/word_breaks.py; }
