# The question for a Wi-Fi password at the bar and at the column, under our compositor (T1897): what the
# keyboard's going and the lock do to "Show Password". UNJUDGED without the compositor's binary.
part wifi-question 6
build() {
  (cd "$kit/apps/shell" && timeout 120 node "$cli" build --entry test/app/wifiQuestion.tsx --css src/app.css --out dist/wifiQuestion.mjs)
}
# The column only: the question opened from the bar's menu stays up only with T2389's change to the
# compositor, and the bar joins this line when that is here.
run() { timeout 200 python3 apps/shell-controls/test/wifi_question.py column; }
