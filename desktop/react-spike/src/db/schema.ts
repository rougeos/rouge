// Tables defined in code; row types are inferred from the definition. A minimal typed query
// builder whose queries declare the tables they depend on.
import type { Param } from "./sqlite.ts";

type ColKind = "integer" | "text" | "real" | "boolean" | "json" | "timestamp";
interface Col<K extends ColKind = ColKind, N extends boolean = boolean> {
  kind: K;
  nullable: N;
  sql: string;
}
type TsOf<K extends ColKind> = K extends "integer" | "real"
  ? number
  : K extends "text"
    ? string
    : K extends "boolean"
      ? boolean
      : K extends "timestamp"
        ? Date
        : unknown;

export const col = {
  integer: (extra = "") => ({ kind: "integer", nullable: false, sql: `INTEGER NOT NULL ${extra}` }) as Col<"integer", false>,
  text: (extra = "") => ({ kind: "text", nullable: false, sql: `TEXT NOT NULL ${extra}` }) as Col<"text", false>,
  real: (extra = "") => ({ kind: "real", nullable: false, sql: `REAL NOT NULL ${extra}` }) as Col<"real", false>,
  boolean: () => ({ kind: "boolean", nullable: false, sql: "INTEGER NOT NULL DEFAULT 0" }) as Col<"boolean", false>,
  timestamp: () => ({ kind: "timestamp", nullable: false, sql: "INTEGER NOT NULL" }) as Col<"timestamp", false>,
  json: () => ({ kind: "json", nullable: true, sql: "TEXT" }) as Col<"json", true>,
  pk: () => ({ kind: "integer", nullable: false, sql: "INTEGER PRIMARY KEY" }) as Col<"integer", false>,
  textPk: () => ({ kind: "text", nullable: false, sql: "TEXT PRIMARY KEY" }) as Col<"text", false>,
};

export type Columns = Record<string, Col>;
export type RowOf<C extends Columns> = {
  [K in keyof C]: C[K]["nullable"] extends true ? TsOf<C[K]["kind"]> | null : TsOf<C[K]["kind"]>;
};

export interface Table<Name extends string = string, C extends Columns = Columns> {
  name: Name;
  columns: C;
  primaryKey: keyof C & string;
  /** Tables whose rows a delete here removes too (ON DELETE CASCADE). */
  cascadesTo: string[];
  createSql: string;
  /** Row type carrier, for inference only. */
  $row: RowOf<C>;
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type AnyTable = Table<string, any>;

export function table<Name extends string, C extends Columns>(
  name: Name,
  columns: C,
  opts: { primaryKey: keyof C & string; cascadesTo?: string[]; extraSql?: string },
): Table<Name, C> {
  const defs = Object.entries(columns).map(([k, c]) => `"${k}" ${c.sql}`);
  if (opts.extraSql) defs.push(opts.extraSql);
  return {
    name,
    columns,
    primaryKey: opts.primaryKey,
    cascadesTo: opts.cascadesTo ?? [],
    createSql: `CREATE TABLE IF NOT EXISTS "${name}" (${defs.join(", ")})`,
    $row: undefined as never,
  };
}

/** Convert between JS values and SQLite storage for a table's columns. */
export function toDb<C extends Columns>(t: Table<string, C>, row: Partial<RowOf<C>>): Record<string, Param> {
  const out: Record<string, Param> = {};
  for (const [k, v] of Object.entries(row)) {
    const kind = t.columns[k]?.kind;
    if (v === undefined) continue;
    if (kind === "boolean") out[k] = v ? 1 : 0;
    else if (kind === "timestamp") out[k] = (v as Date).getTime();
    else if (kind === "json") out[k] = v == null ? null : JSON.stringify(v);
    else out[k] = v as Param;
  }
  return out;
}
export function fromDb<C extends Columns>(t: Table<string, C>, raw: Record<string, unknown>): RowOf<C> {
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(raw)) {
    const kind = t.columns[k]?.kind;
    if (kind === "boolean") out[k] = !!v;
    else if (kind === "timestamp") out[k] = new Date(Number(v));
    else if (kind === "json") out[k] = v == null ? null : JSON.parse(String(v));
    else out[k] = typeof v === "bigint" ? Number(v) : v;
  }
  return out as RowOf<C>;
}

// ---------------------------------------------------------------------------------------
// Queries

type Op = "=" | "!=" | "<" | "<=" | ">" | ">=" | "like";

export interface Query<R> {
  /** Identity: compiled SQL + params + tables. Equal queries share one result. */
  key: string;
  sql: string;
  params: Param[];
  tables: string[];
  /** Set for single-table queries: rows are kept by identity under table:pk. */
  table?: AnyTable;
  map(raw: Record<string, unknown>): R;
}

export class QueryBuilder<C extends Columns> {
  private wheres: { col: string; op: Op; value: Param }[] = [];
  private order: { col: string; dir: "asc" | "desc" }[] = [];
  private lim?: number;
  private extraTables: string[] = [];
  constructor(private t: Table<string, C>) {}
  where<K extends keyof C & string>(col: K, op: Op, value: RowOf<C>[K]): this {
    const v = toDb(this.t, { [col]: value } as Partial<RowOf<C>>)[col] ?? null;
    this.wheres.push({ col, op, value: v });
    return this;
  }
  orderBy(col: keyof C & string, dir: "asc" | "desc" = "asc"): this {
    this.order.push({ col, dir });
    return this;
  }
  limit(n: number): this {
    this.lim = n;
    return this;
  }
  /** Declare extra tables this query depends on. */
  dependsOn(...tables: string[]): this {
    this.extraTables.push(...tables);
    return this;
  }
  build(): Query<RowOf<C>> {
    let sql = `SELECT * FROM "${this.t.name}"`;
    const params: Param[] = [];
    if (this.wheres.length) {
      sql += " WHERE " + this.wheres.map((w) => `"${w.col}" ${w.op} ?`).join(" AND ");
      params.push(...this.wheres.map((w) => w.value));
    }
    if (this.order.length) sql += " ORDER BY " + this.order.map((o) => `"${o.col}" ${o.dir}`).join(", ");
    if (this.lim != null) sql += ` LIMIT ${this.lim}`;
    const tables = [this.t.name, ...this.extraTables].sort();
    const t = this.t;
    return {
      key: JSON.stringify([sql, params, tables]),
      sql,
      params,
      tables,
      table: t as AnyTable,
      map: (raw) => fromDb(t, raw),
    };
  }
}

export function from<C extends Columns>(t: Table<string, C>) {
  return new QueryBuilder(t);
}

/** A raw SQL live query (aggregates, joins). Its tables must be declared. */
export function sql<R = Record<string, unknown>>(text: string, params: Param[], tables: string[]): Query<R> {
  const sorted = [...tables].sort();
  return { key: JSON.stringify([text, params, sorted]), sql: text, params, tables: sorted, map: (r) => r as R };
}
