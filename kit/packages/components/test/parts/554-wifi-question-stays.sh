# The question for a Wi-Fi password, opened from the menu of the bar and of the column, under our
# compositor (T2389): it stays, takes what is typed, is answered, and goes at Escape and at a press
# elsewhere. UNJUDGED without the compositor's binary.
part wifi-question-stays 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry test/app/wifiQuestionStays.tsx --css src/app.css --out dist/wifiQuestionStays.mjs)
}
run() { timeout 240 python3 ../desktop/apps/shell-controls/test/wifi_question_stays.py; }
