// Read the literal permission groups used by the offline recipes and generated examples.
// This is a list of declarations only. Keep unfamiliar values verbatim, including conditions
// and negations. Missing or malformed data must never look like an empty list.
export function permissionRequests(groups: string | undefined): readonly string[] | undefined {
  if (!groups?.trim()) {
    return undefined;
  }

  const requests = new Set<string>();
  let section: string | undefined;
  for (const line of groups.split(/\r?\n/).map(value => value.trim())) {
    if (!line || line.startsWith("#")) {
      continue;
    }
    if (/^\[[^\]]+\]$/.test(line)) {
      section = line;
      continue;
    }
    const equals = line.indexOf("=");
    if (!section || equals < 1) {
      return undefined;
    }

    // A bus name needs its group to say which bus it refers to.
    if (section !== "[Context]") {
      requests.add(`${section} ${line}`);
      continue;
    }
    const key = line.slice(0, equals);
    const value = line.slice(equals + 1);
    // Only split plain lists. An escaped separator may be part of a path.
    if (!/^(sockets|devices|shared|filesystems|features)$/.test(key) || value.includes("\\")) {
      requests.add(line);
      continue;
    }
    const values = value.replace(/;$/, "").split(";");
    if (values.some(item => !item.trim())) {
      return undefined;
    }
    values.forEach(item => requests.add(`${key}=${item};`));
  }
  return section ? Array.from(requests) : undefined;
}
