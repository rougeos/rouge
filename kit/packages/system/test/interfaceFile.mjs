// A service's interface file, for the tests that hold our readers to one.
import assert from "node:assert/strict";

/** The parts of an interface in Varlink's language that these tests need: its types, its methods'
 *  parameters and answers, its errors. A field keeps the comment right above it, where the fixed
 *  words of a `_missing` field are. */
export function readInterface(text) {
  const tokens = [...text.matchAll(/#[^\n]*|->|\[\]|[?:(),]|[\w.]+/g)].map((m) => m[0]);
  let at = 0, comment = "";
  const peek = () => {
    while (tokens[at]?.startsWith("#")) comment += `${tokens[at++].slice(1)} `;
    return tokens[at];
  };
  const next = (want) => {
    const token = peek();
    if (want !== undefined) assert.equal(token, want);
    at++;
    return token;
  };
  const type = () => {
    const token = next();
    if (token === "?") return { optional: type() };
    if (token === "[]") return { list: type() };
    return token === "(" ? group() : { name: token };
  };
  // Fields or, with no type after the first name, the words of an enumeration.
  const group = () => {
    const fields = {}, words = [];
    comment = "";
    while (peek() !== ")") {
      const above = comment, name = next();
      comment = "";
      if (peek() === ":") {
        next();
        fields[name] = { ...type(), above };
      } else words.push(name);
      if (peek() === ",") next();
    }
    next(")");
    return words.length > 0 ? { words } : { fields };
  };
  const it = { name: "", types: {}, methods: {}, errors: [] };
  while (peek() !== undefined) {
    const kind = next(), name = next();
    if (kind === "type") it.types[name] = type();
    else if (kind === "error") { it.errors.push(name); type(); }
    else if (kind === "method") { const parameters = type(); next("->"); it.methods[name] = { parameters, answer: type() }; }
    else { assert.equal(kind, "interface"); it.name = name; }
  }
  return it;
}
