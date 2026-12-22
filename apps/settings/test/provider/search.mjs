export class TrialIndex {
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
