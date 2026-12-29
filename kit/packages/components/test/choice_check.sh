# TEMPORARY (T2623): the checks the change touches, then the new ones without it. From kit/.
parts=assistive,lists,tables,icon-grid,row-menu,table-open,initial-selection,given-selection
echo "== types"; npm run typecheck 2>&1 | tail -15; echo "types exit ${PIPESTATUS[0]}"
echo "== translations"; node packages/cli/node/cli.mjs intl check --all 2>&1 | grep -E "components|broken: [1-9]| [1-9][0-9]* (broken|missing|stale)" | head; echo "intl exit ${PIPESTATUS[0]}"
echo "== package tests"; (cd packages/components && node --test test/*.test.mjs 2>&1 | grep -E "^ℹ (tests|pass|fail)|^✖" | head -20)
echo "== behaviour"; eval "$(tests/lib/session.sh start 1 pixman)"
bash packages/components/test/behaviour.sh --only $parts > /tmp/b.log 2>&1; echo "behaviour exit $?"
echo "PASS $(grep -cE '^PASS' /tmp/b.log) FAIL $(grep -cE '^FAIL' /tmp/b.log) UNJUDGED $(grep -cE '^UNJUDGED' /tmp/b.log)"
grep -E "^(FAIL|UNJUDGED)|assistive\.choice" /tmp/b.log | cut -c1-600 | head -30; grep -iE "parts?\b.*(ran|run|pass|fail)|^== " /tmp/b.log | tail -15 | cut -c1-200; tail -4 /tmp/b.log | cut -c1-300
echo "== WITHOUT THE CHANGE"
git fetch -q --depth 1 origin kit/joint-73 && git show FETCH_HEAD:kit/packages/components/src/selectable.ts > packages/components/src/selectable.ts
(cd packages/components && node --test test/selectable.test.mjs 2>&1 | grep -E "^ℹ (tests|pass|fail)|^✖" | head -12)
bash packages/components/test/behaviour.sh --only assistive 2>&1 | grep -E "^(FAIL|PASS)|UNJUDGED" | grep -E "assistive\.choice|UNJUDGED|FAIL" | cut -c1-600
git checkout -q packages/components/src/selectable.ts; tests/lib/session.sh stop
