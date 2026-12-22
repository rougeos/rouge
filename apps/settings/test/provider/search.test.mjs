// Test the lifetime of search hits with the same rows.json as the packaging trial.
// One provider, one active deployment. Searching never starts its command.
import assert from "node:assert/strict";
import { test } from "node:test";
import { openSession } from "./session.mjs";

class TrialIndex {
  #entries = [];

  replace(deployment, rows) {
    // Even a rollback to the same package starts a fresh set of valid hits.
    this.#entries = rows.map(id => Object.freeze({ deployment, id }));
  }

  search(query) {
    return this.#entries.filter(hit => hit.id.startsWith(query.toLowerCase()));
  }

  resolve(hit) {
    return this.#entries.includes(hit) ? hit.id : undefined;
  }
}

test("search follows installed rows independently of the running provider", async t => {
  const index = new TrialIndex();
  index.replace("v1", ["mail"]);
  const [mail] = index.search("Ma");
  assert.deepEqual(mail, { deployment: "v1", id: "mail" });
  assert.deepEqual(index.search("Cal"), []);

  const ready = Promise.withResolvers();
  const session = openSession(state => {
    if (state.status !== "loading") {
      ready.resolve(state.status);
    }
  });
  t.after(session.close);
  assert.equal(await ready.promise, "off");
  session.close();
  assert.equal(index.resolve(index.search("mail")[0]), "mail");

  index.replace("v2", ["mail", "calendar"]);
  assert.equal(index.resolve(mail), undefined);
  const [calendar] = index.search("Cal");
  assert.deepEqual(calendar, { deployment: "v2", id: "calendar" });
  assert.equal(index.resolve(calendar), "calendar");

  index.replace("v1", ["mail"]);
  assert.equal(index.resolve(calendar), undefined);
  assert.deepEqual(index.search("Cal"), []);
  assert.equal(index.resolve(mail), undefined);
  assert.equal(index.resolve(index.search("Ma")[0]), "mail");

  index.replace(undefined, []);
  assert.deepEqual(index.search(""), []);
});
