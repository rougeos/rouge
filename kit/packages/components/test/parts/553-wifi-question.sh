# The question for a Wi-Fi password at the bar and at the column, under our compositor (T1897): what the
# keyboard's going and the lock do to "Show Password". UNJUDGED without the compositor's binary.
part wifi-question 6
build() {
  (cd "$kit/../desktop/apps/shell" && timeout 120 node "$cli" build --entry test/app/wifiQuestion.tsx --css src/app.css --out dist/wifiQuestion.mjs)
}
run() { timeout 400 python3 ../desktop/apps/shell-controls/test/wifi_question.py bar column; }
