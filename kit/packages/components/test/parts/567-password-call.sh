# A call that takes passwords: written and sent from the fields themselves, and only as the list of such
# calls has it, against a stand-in for the service (D248, T1825).
part password-call 2
build() { (cd "$kit/packages/components/test/app" && timeout 120 node "$cli" build --entry passwordCall.tsx --css app.css --out dist/passwordCall.mjs); }
run() { timeout 300 python3 packages/components/test/password_call.py; }
