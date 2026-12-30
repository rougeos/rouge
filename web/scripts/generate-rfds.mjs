// Build-time RFD generator: reads ../decisions/D*.md and ../decisions/README.md (strictly read-only)
// and writes compact TypeScript index + per-RFD rendered HTML modules into web/src/generated/.
// Run from web/: `./yarn generate:rfds`
import {
  mkdirSync,
  readdirSync,
  readFileSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import {dirname, posix, resolve} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const webDir = resolve(scriptDir, "..");
const decisionsDir = resolve(webDir, "../decisions");
const generatedDir = resolve(webDir, "src/generated");
const generatedRfdsDir = resolve(generatedDir, "rfds");

const VALID_STATUSES = new Set([
  "decided",
  "refined",
  "superseded",
  "reversed",
]);
const FALLBACK_CATEGORY = "Uncategorized";
export const REPO_URL_PLACEHOLDER = "__BRAND_REPO_URL__";

function escapeHtml(text) {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function normalizeDecisionId(raw) {
  const trimmed = raw.trim();
  const match = trimmed.match(/^[dD]0*(\d+)$/);
  if (!match) {
    return trimmed;
  }
  return `D${Number.parseInt(match[1], 10)}`;
}

function decisionNumber(id) {
  const match = id.match(/^D(\d+)$/);
  if (!match) {
    throw new Error(`generate-rfds: invalid decision id "${id}"`);
  }
  return Number.parseInt(match[1], 10);
}

function parseYamlScalar(raw) {
  const value = raw.trim();
  if (value.length === 0) {
    return "";
  }
  if (value.startsWith('"') && value.endsWith('"')) {
    try {
      const parsed = JSON.parse(value);
      if (typeof parsed === "string") {
        return parsed;
      }
    } catch {
      return value.slice(1, -1);
    }
  }
  if (value.startsWith("'") && value.endsWith("'")) {
    return value.slice(1, -1).replaceAll("''", "'");
  }
  return value;
}

function parseInlineArray(raw) {
  const inner = raw.slice(1, -1).trim();
  if (inner.length === 0) {
    return [];
  }
  return inner
    .split(",")
    .map(item => parseYamlScalar(item))
    .filter(item => item.length > 0);
}

function parseFrontMatter(text, fileName) {
  const match = text.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/);
  if (!match) {
    throw new Error(`generate-rfds: ${fileName} is missing YAML front matter`);
  }

  const rawFrontMatter = match[1];
  const body = match[2];
  const fields = {};
  const listFields = new Set([
    "supersedes",
    "superseded_by",
    "refines",
    "refined_by",
    "specs",
  ]);

  let activeListKey = undefined;

  for (const line of rawFrontMatter.split(/\r?\n/)) {
    if (line.trim().length === 0) {
      continue;
    }

    const listItemMatch = line.match(/^\s+-\s+(.*)$/);
    if (listItemMatch && activeListKey !== undefined) {
      const parsedItem = parseYamlScalar(listItemMatch[1]);
      if (parsedItem.length > 0) {
        fields[activeListKey].push(parsedItem);
      }
      continue;
    }

    const keyMatch = line.match(/^([a-zA-Z0-9_]+):(.*)$/);
    if (!keyMatch) {
      throw new Error(
        `generate-rfds: unexpected front matter line in ${fileName}: ${line}`
      );
    }

    const key = keyMatch[1];
    const rawValue = keyMatch[2].trim();

    if (listFields.has(key)) {
      if (rawValue.length === 0) {
        fields[key] = [];
        activeListKey = key;
      } else if (rawValue.startsWith("[") && rawValue.endsWith("]")) {
        fields[key] = parseInlineArray(rawValue);
        activeListKey = undefined;
      } else {
        fields[key] = [parseYamlScalar(rawValue)];
        activeListKey = undefined;
      }
    } else {
      fields[key] = parseYamlScalar(rawValue);
      activeListKey = undefined;
    }
  }

  return {fields, body};
}

function parseReadmeCategories(readmeText) {
  const categoryOrder = [];
  const categoryByFile = new Map();
  let inIndex = false;
  let currentCategory = undefined;

  for (const line of readmeText.split(/\r?\n/)) {
    if (/^##\s+Index\s*$/.test(line)) {
      inIndex = true;
      continue;
    }
    if (inIndex && /^##\s+/.test(line)) {
      break;
    }
    if (!inIndex) {
      continue;
    }
    const headingMatch = line.match(/^###\s+(.+?)\s*$/);
    if (headingMatch) {
      currentCategory = headingMatch[1];
      if (!categoryOrder.includes(currentCategory)) {
        categoryOrder.push(currentCategory);
      }
      continue;
    }
    if (currentCategory !== undefined) {
      const rowMatch = line.match(/^\|\s*\[D\d+\]\(([^)]+)\)\s*\|/);
      if (rowMatch) {
        categoryByFile.set(rowMatch[1].trim(), currentCategory);
      }
    }
  }

  return {categoryOrder, categoryByFile};
}

function deduplicateIds(values) {
  const seen = new Set();
  const result = [];
  for (const raw of values) {
    const normalized = normalizeDecisionId(raw);
    if (normalized.length > 0 && !seen.has(normalized)) {
      seen.add(normalized);
      result.push(normalized);
    }
  }
  return result;
}

function stripLeadingH1(body) {
  const lines = body.split(/\r?\n/);
  let index = 0;
  while (index < lines.length && lines[index].trim().length === 0) {
    index += 1;
  }
  if (index < lines.length && /^#\s+/.test(lines[index])) {
    index += 1;
    while (index < lines.length && lines[index].trim().length === 0) {
      index += 1;
    }
  }
  return lines.slice(index).join("\n");
}

function stripMarkdownToPlainText(text) {
  return text
    .replace(/`([^`]+)`/g, "$1")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/\*\*([^*]+)\*\*/g, "$1")
    .replace(/\*([^*]+)\*/g, "$1")
    .replace(/~~([^~]+)~~/g, "$1")
    .replace(/\s+/g, " ")
    .trim();
}

function extractSummary(bodyWithoutH1) {
  const lines = bodyWithoutH1.split(/\r?\n/);
  const paragraphLines = [];

  for (const line of lines) {
    const trimmed = line.trim();
    if (trimmed.length === 0) {
      if (paragraphLines.length > 0) {
        break;
      }
      continue;
    }
    if (
      paragraphLines.length === 0 &&
      (/^(#{1,6})\s/.test(trimmed) ||
        trimmed.startsWith("```") ||
        /^>\s?/.test(trimmed) ||
        /^[-*+]\s/.test(trimmed) ||
        /^\d+\.\s/.test(trimmed) ||
        trimmed.startsWith("|"))
    ) {
      continue;
    }
    if (
      paragraphLines.length > 0 &&
      (/^(#{1,6})\s/.test(trimmed) || trimmed.startsWith("```"))
    ) {
      break;
    }
    paragraphLines.push(trimmed);
  }

  const fullSummary = stripMarkdownToPlainText(paragraphLines.join(" "));
  const maxLength = 220;
  if (fullSummary.length <= maxLength) {
    return fullSummary;
  }
  const clipped = fullSummary.slice(0, maxLength);
  const lastSpace = clipped.lastIndexOf(" ");
  const clean = lastSpace > 120 ? clipped.slice(0, lastSpace) : clipped;
  return `${clean.replace(/[.,;:\s]+$/, "")}…`;
}

function slugifyHeading(text, seenSlugs) {
  const base = stripMarkdownToPlainText(text)
    .toLowerCase()
    .replace(/[^a-z0-9\s-]/g, "")
    .trim()
    .replace(/\s+/g, "-")
    .replace(/-+/g, "-");
  const clean = base.length > 0 ? base : "section";
  const count = seenSlugs.get(clean) ?? 0;
  seenSlugs.set(clean, count + 1);
  return count === 0 ? clean : `${clean}-${count + 1}`;
}

function rewriteHref(rawHref, fileToId) {
  const href = rawHref.trim();
  if (href.length === 0) {
    return undefined;
  }

  if (href.startsWith("#")) {
    return {href, isExternal: false, isInternalRfd: false};
  }

  if (/^https?:\/\//i.test(href)) {
    return {href, isExternal: true, isInternalRfd: false};
  }

  // Disallow any other scheme (javascript:, data:, mailto:, etc. unless explicitly safe).
  if (/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(href)) {
    return undefined;
  }

  const hashIndex = href.indexOf("#");
  const pathPart = hashIndex >= 0 ? href.slice(0, hashIndex) : href;
  const fragment = hashIndex >= 0 ? href.slice(hashIndex) : "";

  // Sibling decision record link: D018-from-source-base.md or ./D018-from-source-base.md
  const decisionMatch = pathPart.match(/^(?:\.\/)?(D\d+[^/]*\.md)$/);
  if (decisionMatch) {
    const targetFile = decisionMatch[1];
    const resolvedId = fileToId.get(targetFile);
    if (resolvedId !== undefined) {
      return {
        href: `/rfds/${resolvedId}${fragment}`,
        isExternal: false,
        isInternalRfd: true,
      };
    }
    const idPrefix = targetFile.match(/^D0*(\d+)/);
    if (idPrefix) {
      return {
        href: `/rfds/D${Number.parseInt(idPrefix[1], 10)}${fragment}`,
        isExternal: false,
        isInternalRfd: true,
      };
    }
  }

  // Repo-relative path from decisions/ (e.g. ../specs/07-from-source-base.md, ../AGENTS.md)
  const resolvedFromRepo = posix.normalize(posix.join("decisions", pathPart));
  if (!resolvedFromRepo.startsWith("..") && resolvedFromRepo !== ".") {
    const cleanPath = resolvedFromRepo.replace(/^\/+/, "");
    const isDirectory = pathPart.endsWith("/");
    const gitMode = isDirectory ? "tree" : "blob";
    return {
      href: `${REPO_URL_PLACEHOLDER}/${gitMode}/main/${cleanPath}${fragment}`,
      isExternal: true,
      isInternalRfd: false,
    };
  }

  return undefined;
}

function renderInline(text, fileToId) {
  // 1. Extract code spans first so nothing inside backticks is transformed.
  const tokens = [];
  const placeholder = index => `\u0000T${index}\u0000`;

  let working = text.replace(
    /(``+)([\s\S]*?)\1|`([^`\n]+)`/g,
    (_match, _multiTick, multiCode, singleCode) => {
      const code = multiCode !== undefined ? multiCode.trim() : singleCode;
      const tokenIndex = tokens.length;
      tokens.push(`<code>${escapeHtml(code)}</code>`);
      return placeholder(tokenIndex);
    }
  );

  // 2. Parse markdown links [label](href) while preserving placeholders inside label.
  let linkResult = "";
  let cursor = 0;
  while (cursor < working.length) {
    const openBracket = working.indexOf("[", cursor);
    if (openBracket === -1) {
      linkResult += working.slice(cursor);
      break;
    }

    // Find matching ]
    let closeBracket = -1;
    let depth = 0;
    for (let i = openBracket; i < working.length; i += 1) {
      if (working[i] === "[") {
        depth += 1;
      } else if (working[i] === "]") {
        depth -= 1;
        if (depth === 0) {
          closeBracket = i;
          break;
        }
      }
    }

    if (closeBracket === -1 || working[closeBracket + 1] !== "(") {
      linkResult += working.slice(cursor, openBracket + 1);
      cursor = openBracket + 1;
      continue;
    }

    // Find matching ) with balanced parentheses inside URL
    let closeParen = -1;
    let parenDepth = 0;
    for (let i = closeBracket + 1; i < working.length; i += 1) {
      if (working[i] === "(") {
        parenDepth += 1;
      } else if (working[i] === ")") {
        parenDepth -= 1;
        if (parenDepth === 0) {
          closeParen = i;
          break;
        }
      }
    }

    if (closeParen === -1) {
      linkResult += working.slice(cursor, openBracket + 1);
      cursor = openBracket + 1;
      continue;
    }

    linkResult += working.slice(cursor, openBracket);
    const rawLabel = working.slice(openBracket + 1, closeBracket);
    const rawHref = working.slice(closeBracket + 2, closeParen);
    const renderedLabel = formatTextRuns(escapeHtml(rawLabel), tokens);
    const rewritten = rewriteHref(rawHref, fileToId);

    const tokenIndex = tokens.length;
    if (rewritten === undefined) {
      tokens.push(renderedLabel);
    } else if (rewritten.isExternal) {
      tokens.push(
        `<a href="${escapeHtml(rewritten.href)}" target="_blank" rel="noreferrer">${renderedLabel}</a>`
      );
    } else if (rewritten.isInternalRfd) {
      const safeHref = escapeHtml(rewritten.href);
      tokens.push(
        `<a href="${safeHref}" data-rfd-link="${safeHref}">${renderedLabel}</a>`
      );
    } else {
      tokens.push(
        `<a href="${escapeHtml(rewritten.href)}">${renderedLabel}</a>`
      );
    }

    linkResult += placeholder(tokenIndex);
    cursor = closeParen + 1;
  }

  // 3. Escape all remaining raw HTML and apply bold / italic / strikethrough.
  const escaped = escapeHtml(linkResult);
  return formatTextRuns(escaped, tokens);
}

function formatTextRuns(escapedText, tokens) {
  let out = escapedText;
  // Bold: **text**
  out = out.replace(
    /\*\*([^\n*](?:[\s\S]*?[^\n*])?)\*\*/g,
    "<strong>$1</strong>"
  );
  // Strikethrough: ~~text~~
  out = out.replace(/~~([^\n~](?:[\s\S]*?[^\n~])?)~~/g, "<del>$1</del>");
  // Italic: *text* (avoid matching stray spaces)
  out = out.replace(/\*([^\s*](?:[^*\n]*?[^\s*])?)\*/g, "<em>$1</em>");
  // Italic with underscores only on word boundaries (never inside snake_case)
  out = out.replace(
    /(^|[\s([{"'])_([^\s_](?:[^_\n]*?[^\s_])?)_(?=$|[\s.,;:!?)}\]"'])/g,
    "$1<em>$2</em>"
  );

  // Restore tokens (may be nested if links contained code spans)
  let previous = "";
  while (out !== previous) {
    previous = out;
    out = out.replace(/\0T(\d+)\0/g, (_m, idx) => tokens[Number(idx)] ?? "");
  }

  return out;
}

function splitTableRow(line) {
  const trimmed = line.trim().replace(/^\|/, "").replace(/\|$/, "");
  const cells = [];
  let current = "";
  let inCode = false;
  for (let i = 0; i < trimmed.length; i += 1) {
    const ch = trimmed[i];
    if (ch === "`") {
      inCode = !inCode;
      current += ch;
    } else if (ch === "\\" && trimmed[i + 1] === "|") {
      current += "|";
      i += 1;
    } else if (ch === "|" && !inCode) {
      cells.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  cells.push(current.trim());
  return cells;
}

function parseTableSeparator(line) {
  const trimmed = line.trim();
  if (!trimmed.includes("|") || !trimmed.includes("-")) {
    return undefined;
  }
  const cells = splitTableRow(trimmed);
  if (cells.length === 0) {
    return undefined;
  }
  const alignments = [];
  for (const cell of cells) {
    if (!/^:?-{3,}:?$/.test(cell)) {
      return undefined;
    }
    if (cell.startsWith(":") && cell.endsWith(":")) {
      alignments.push("center");
    } else if (cell.endsWith(":")) {
      alignments.push("right");
    } else {
      alignments.push("left");
    }
  }
  return alignments;
}

function isBlockStart(lines, index) {
  const line = lines[index];
  const trimmed = line.trim();
  if (trimmed.length === 0) {
    return true;
  }
  if (trimmed.startsWith("```")) {
    return true;
  }
  if (/^#{1,6}\s+/.test(trimmed)) {
    return true;
  }
  if (/^(-{3,}|\*{3,}|_{3,})$/.test(trimmed)) {
    return true;
  }
  if (/^>\s?/.test(trimmed)) {
    return true;
  }
  if (/^(\s*)([-*+]|(\d+)\.)\s+/.test(line)) {
    return true;
  }
  if (
    trimmed.startsWith("|") &&
    index + 1 < lines.length &&
    parseTableSeparator(lines[index + 1]) !== undefined
  ) {
    return true;
  }
  return false;
}

function parseListBlock(lines, startIndex, baseIndent, fileToId) {
  const firstMatch = lines[startIndex].match(/^(\s*)([-*+]|(\d+)\.)\s+(.*)$/);
  if (!firstMatch) {
    return {html: "", nextIndex: startIndex};
  }

  const isOrdered = firstMatch[3] !== undefined;
  const startAttr =
    isOrdered && firstMatch[3] !== "1"
      ? ` start="${Number.parseInt(firstMatch[3], 10)}"`
      : "";
  const tag = isOrdered ? "ol" : "ul";
  const items = [];
  let i = startIndex;

  while (i < lines.length) {
    const line = lines[i];
    if (line.trim().length === 0) {
      // Blank line ends list unless followed by another item at same indent
      let peek = i + 1;
      while (peek < lines.length && lines[peek].trim().length === 0) {
        peek += 1;
      }
      if (peek >= lines.length) {
        i = peek;
        break;
      }
      const nextItemMatch = lines[peek].match(/^(\s*)([-*+]|(\d+)\.)\s+/);
      if (
        nextItemMatch &&
        nextItemMatch[1].length === baseIndent &&
        (nextItemMatch[3] !== undefined) === isOrdered
      ) {
        i = peek;
        continue;
      }
      break;
    }

    const itemMatch = line.match(/^(\s*)([-*+]|(\d+)\.)\s+(.*)$/);
    if (!itemMatch) {
      break;
    }

    const indent = itemMatch[1].length;
    const itemOrdered = itemMatch[3] !== undefined;
    if (
      indent < baseIndent ||
      (indent === baseIndent && itemOrdered !== isOrdered)
    ) {
      break;
    }

    if (indent > baseIndent) {
      // Nested list attached to previous item
      const nested = parseListBlock(lines, i, indent, fileToId);
      if (items.length > 0) {
        items[items.length - 1].nestedHtml.push(nested.html);
      }
      i = nested.nextIndex;
      continue;
    }

    const textLines = [itemMatch[4].trim()];
    const nestedHtml = [];
    i += 1;

    while (i < lines.length) {
      const nextLine = lines[i];
      if (nextLine.trim().length === 0) {
        break;
      }
      const nextListMatch = nextLine.match(/^(\s*)([-*+]|(\d+)\.)\s+/);
      if (nextListMatch) {
        if (nextListMatch[1].length > baseIndent) {
          const nested = parseListBlock(
            lines,
            i,
            nextListMatch[1].length,
            fileToId
          );
          nestedHtml.push(nested.html);
          i = nested.nextIndex;
          continue;
        }
        break;
      }
      const leadingSpaces = nextLine.match(/^(\s*)/)[1].length;
      if (leadingSpaces > baseIndent) {
        textLines.push(nextLine.trim());
        i += 1;
        continue;
      }
      break;
    }

    items.push({text: textLines.join(" "), nestedHtml});
  }

  const renderedItems = items
    .map(
      item =>
        `<li>${renderInline(item.text, fileToId)}${item.nestedHtml.join("")}</li>`
    )
    .join("");

  return {html: `<${tag}${startAttr}>${renderedItems}</${tag}>`, nextIndex: i};
}

function renderMarkdownBlocks(markdown, fileToId, seenSlugs) {
  const lines = markdown.split(/\r?\n/);
  const htmlParts = [];
  let i = 0;

  while (i < lines.length) {
    const line = lines[i];
    const trimmed = line.trim();

    if (trimmed.length === 0) {
      i += 1;
      continue;
    }

    // Fenced code block
    const fenceMatch = trimmed.match(/^```([a-zA-Z0-9_-]*)\s*$/);
    if (fenceMatch) {
      const lang = fenceMatch[1];
      const codeLines = [];
      i += 1;
      while (i < lines.length && !/^```\s*$/.test(lines[i].trim())) {
        codeLines.push(lines[i]);
        i += 1;
      }
      if (i < lines.length) {
        i += 1;
      }
      const langAttr =
        lang.length > 0 ? ` data-lang="${escapeHtml(lang)}"` : "";
      htmlParts.push(
        `<pre${langAttr}><code>${escapeHtml(codeLines.join("\n"))}</code></pre>`
      );
      continue;
    }

    // Heading
    const headingMatch = trimmed.match(/^(#{1,6})\s+(.+?)\s*$/);
    if (headingMatch) {
      const level = Math.min(Math.max(headingMatch[1].length, 2), 6);
      const content = headingMatch[2];
      const slug = slugifyHeading(content, seenSlugs);
      htmlParts.push(
        `<h${level} id="${escapeHtml(slug)}">${renderInline(content, fileToId)}</h${level}>`
      );
      i += 1;
      continue;
    }

    // Horizontal rule
    if (/^(-{3,}|\*{3,}|_{3,})$/.test(trimmed)) {
      htmlParts.push("<hr />");
      i += 1;
      continue;
    }

    // Table
    if (trimmed.startsWith("|") && i + 1 < lines.length) {
      const alignments = parseTableSeparator(lines[i + 1]);
      if (alignments !== undefined) {
        const headers = splitTableRow(trimmed);
        i += 2;
        const rows = [];
        while (i < lines.length && lines[i].trim().startsWith("|")) {
          rows.push(splitTableRow(lines[i]));
          i += 1;
        }
        const theadCells = headers
          .map((cell, colIndex) => {
            const align = alignments[colIndex];
            const alignAttr =
              align && align !== "left" ? ` data-align="${align}"` : "";
            return `<th${alignAttr}>${renderInline(cell, fileToId)}</th>`;
          })
          .join("");
        const tbodyRows = rows
          .map(row => {
            const cells = headers
              .map((_, colIndex) => {
                const align = alignments[colIndex];
                const alignAttr =
                  align && align !== "left" ? ` data-align="${align}"` : "";
                return `<td${alignAttr}>${renderInline(row[colIndex] ?? "", fileToId)}</td>`;
              })
              .join("");
            return `<tr>${cells}</tr>`;
          })
          .join("");
        htmlParts.push(
          `<div class="rfd-table-wrap"><table><thead><tr>${theadCells}</tr></thead><tbody>${tbodyRows}</tbody></table></div>`
        );
        continue;
      }
    }

    // Blockquote
    if (/^>\s?/.test(trimmed)) {
      const quoteLines = [];
      while (i < lines.length && /^>\s?/.test(lines[i].trim())) {
        quoteLines.push(lines[i].trim().replace(/^>\s?/, ""));
        i += 1;
      }
      const innerHtml = renderMarkdownBlocks(
        quoteLines.join("\n"),
        fileToId,
        seenSlugs
      );
      htmlParts.push(`<blockquote>${innerHtml}</blockquote>`);
      continue;
    }

    // List
    const listMatch = line.match(/^(\s*)([-*+]|(\d+)\.)\s+/);
    if (listMatch) {
      const parsed = parseListBlock(lines, i, listMatch[1].length, fileToId);
      htmlParts.push(parsed.html);
      i = parsed.nextIndex;
      continue;
    }

    // Paragraph
    const paraLines = [trimmed];
    i += 1;
    while (i < lines.length && !isBlockStart(lines, i)) {
      paraLines.push(lines[i].trim());
      i += 1;
    }
    htmlParts.push(`<p>${renderInline(paraLines.join(" "), fileToId)}</p>`);
  }

  return htmlParts.join("\n");
}

function writeIfChanged(filePath, nextContent) {
  try {
    const existing = readFileSync(filePath, "utf8");
    if (existing === nextContent) {
      return false;
    }
  } catch {
    // File does not exist yet.
  }
  writeFileSync(filePath, nextContent, "utf8");
  return true;
}

export function generateRfds() {
  const readmeText = readFileSync(resolve(decisionsDir, "README.md"), "utf8");
  const {categoryOrder, categoryByFile} = parseReadmeCategories(readmeText);

  const fileNames = readdirSync(decisionsDir)
    .filter(name => /^D\d+.*\.md$/.test(name))
    .sort();

  const parsedEntries = [];
  const fileToId = new Map();
  const seenIds = new Set();

  for (const fileName of fileNames) {
    const raw = readFileSync(resolve(decisionsDir, fileName), "utf8");
    const {fields, body} = parseFrontMatter(raw, fileName);

    if (!fields.id || !fields.title || !fields.status || !fields.date) {
      throw new Error(
        `generate-rfds: ${fileName} is missing required front matter (id, title, status, date)`
      );
    }

    const id = normalizeDecisionId(fields.id);
    if (seenIds.has(id)) {
      throw new Error(
        `generate-rfds: duplicate decision id "${id}" in ${fileName}`
      );
    }
    seenIds.add(id);

    const number = decisionNumber(id);
    const rawStatus = fields.status.toLowerCase();
    const status = VALID_STATUSES.has(rawStatus) ? rawStatus : "decided";
    const slug = fileName.replace(/\.md$/, "");
    const category = categoryByFile.get(fileName) ?? FALLBACK_CATEGORY;

    fileToId.set(fileName, id);
    parsedEntries.push({
      id,
      number,
      slug,
      fileName,
      title: fields.title,
      status,
      date: fields.date,
      decidedBy: fields.decided_by || "",
      category,
      supersedes: deduplicateIds(fields.supersedes ?? []),
      supersededBy: deduplicateIds(fields.superseded_by ?? []),
      refines: deduplicateIds(fields.refines ?? []),
      refinedBy: deduplicateIds(fields.refined_by ?? []),
      specs: (fields.specs ?? []).map(spec => spec.replace(/^\.?\//, "")),
      body,
    });
  }

  parsedEntries.sort((a, b) => a.number - b.number);

  const usedCategories = new Set(parsedEntries.map(entry => entry.category));
  const categories = categoryOrder.filter(cat => usedCategories.has(cat));
  if (
    usedCategories.has(FALLBACK_CATEGORY) &&
    !categories.includes(FALLBACK_CATEGORY)
  ) {
    categories.push(FALLBACK_CATEGORY);
  }

  mkdirSync(generatedRfdsDir, {recursive: true});

  const indexEntries = [];
  const counts = {
    total: parsedEntries.length,
    decided: 0,
    refined: 0,
    superseded: 0,
    reversed: 0,
  };
  const expectedFiles = new Set();
  let writtenFiles = 0;

  for (const entry of parsedEntries) {
    counts[entry.status] += 1;
    const bodyWithoutH1 = stripLeadingH1(entry.body);
    const summary = extractSummary(bodyWithoutH1);
    const html = renderMarkdownBlocks(bodyWithoutH1, fileToId, new Map());

    indexEntries.push({
      id: entry.id,
      number: entry.number,
      slug: entry.slug,
      fileName: entry.fileName,
      title: entry.title,
      status: entry.status,
      date: entry.date,
      decidedBy: entry.decidedBy,
      category: entry.category,
      summary,
      supersedes: entry.supersedes,
      supersededBy: entry.supersededBy,
      refines: entry.refines,
      refinedBy: entry.refinedBy,
      specs: entry.specs,
    });

    const detailFileName = `${entry.id}.ts`;
    expectedFiles.add(detailFileName);
    const detailSource = [
      "// Generated by web/scripts/generate-rfds.mjs — do not edit.",
      `export const html: string = ${JSON.stringify(html)}`,
      "",
    ].join("\n");

    if (
      writeIfChanged(resolve(generatedRfdsDir, detailFileName), detailSource)
    ) {
      writtenFiles += 1;
    }
  }

  // Prune stale generated RFD detail modules if a decision file was removed.
  for (const existing of readdirSync(generatedRfdsDir)) {
    if (existing.endsWith(".ts") && !expectedFiles.has(existing)) {
      unlinkSync(resolve(generatedRfdsDir, existing));
    }
  }

  const indexSource = [
    "// Generated by web/scripts/generate-rfds.mjs — do not edit.",
    "export type RfdStatus = 'decided' | 'refined' | 'superseded' | 'reversed'",
    "",
    "export interface RfdMeta {",
    "  readonly id: string",
    "  readonly number: number",
    "  readonly slug: string",
    "  readonly fileName: string",
    "  readonly title: string",
    "  readonly status: RfdStatus",
    "  readonly date: string",
    "  readonly decidedBy: string",
    "  readonly category: string",
    "  readonly summary: string",
    "  readonly supersedes: readonly string[]",
    "  readonly supersededBy: readonly string[]",
    "  readonly refines: readonly string[]",
    "  readonly refinedBy: readonly string[]",
    "  readonly specs: readonly string[]",
    "}",
    "",
    "export interface RfdStatusCounts {",
    "  readonly total: number",
    "  readonly decided: number",
    "  readonly refined: number",
    "  readonly superseded: number",
    "  readonly reversed: number",
    "}",
    "",
    `export const RFD_REPO_URL_PLACEHOLDER = ${JSON.stringify(REPO_URL_PLACEHOLDER)}`,
    "",
    `export const RFD_CATEGORIES: readonly string[] = ${JSON.stringify(categories)}`,
    "",
    `export const RFD_COUNTS: RfdStatusCounts = ${JSON.stringify(counts)}`,
    "",
    `export const RFD_INDEX: readonly RfdMeta[] = ${JSON.stringify(indexEntries)}`,
    "",
  ].join("\n");

  if (writeIfChanged(resolve(generatedDir, "rfdIndex.ts"), indexSource)) {
    writtenFiles += 1;
  }

  return {
    total: parsedEntries.length,
    categories: categories.length,
    counts,
    writtenFiles,
  };
}

const isDirectRun =
  process.argv[1] !== undefined &&
  import.meta.url === pathToFileURL(resolve(process.argv[1])).href;

if (isDirectRun) {
  const result = generateRfds();
  console.log(
    `generate-rfds: ${result.total} records across ${result.categories} categories ` +
      `(decided: ${result.counts.decided}, refined: ${result.counts.refined}, ` +
      `superseded: ${result.counts.superseded}, reversed: ${result.counts.reversed}; ` +
      `updated ${result.writtenFiles} file(s))`
  );
}
