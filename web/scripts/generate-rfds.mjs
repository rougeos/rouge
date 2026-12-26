// Build-time RFD generator: reads ../decisions/ (strictly read-only) for canonical
// metadata and SHA-256 hashes, layered with curated external-audience editions in
// web/src/content/rfds/D*.md, and writes compact TypeScript modules into web/src/generated/.
// Run from web/: `npm run generate:rfds`
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs'
import { dirname, posix, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const scriptDir = dirname(fileURLToPath(import.meta.url))
export const webDir = resolve(scriptDir, '..')
export const decisionsDir = resolve(webDir, '../decisions')
export const curatedRfdsDir = resolve(webDir, 'src/content/rfds')
const generatedDir = resolve(webDir, 'src/generated')
const generatedRfdsDir = resolve(generatedDir, 'rfds')

const VALID_STATUSES = new Set(['decided', 'refined', 'superseded', 'reversed'])
const VALID_VISIBILITIES = new Set(['featured', 'public', 'internal'])
const FALLBACK_CATEGORY = 'Uncategorized'
export const REPO_URL_PLACEHOLDER = '__BRAND_REPO_URL__'
export const BRAND_NAME_PLACEHOLDER = '__BRAND_NAME__'

function escapeHtml(text) {
  return text
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;')
}

export function normalizeDecisionId(raw) {
  const trimmed = raw.trim()
  const match = trimmed.match(/^[dD]0*(\d+)$/)
  if (!match) {
    return trimmed
  }
  return `D${Number.parseInt(match[1], 10)}`
}

function decisionNumber(id) {
  const match = id.match(/^D(\d+)$/)
  if (!match) {
    throw new Error(`generate-rfds: invalid decision id "${id}"`)
  }
  return Number.parseInt(match[1], 10)
}

export function computeSourceHash(filePath) {
  return createHash('sha256').update(readFileSync(filePath)).digest('hex').slice(0, 12)
}

function parseYamlScalar(raw) {
  const value = raw.trim()
  if (value.length === 0) {
    return ''
  }
  if (value.startsWith('"') && value.endsWith('"')) {
    try {
      const parsed = JSON.parse(value)
      if (typeof parsed === 'string') {
        return parsed
      }
    } catch {
      return value.slice(1, -1)
    }
  }
  if (value.startsWith("'") && value.endsWith("'")) {
    return value.slice(1, -1).replaceAll("''", "'")
  }
  return value
}

function parseInlineArray(raw) {
  const inner = raw.slice(1, -1).trim()
  if (inner.length === 0) {
    return []
  }
  return inner
    .split(',')
    .map(item => parseYamlScalar(item))
    .filter(item => item.length > 0)
}

export function parseFrontMatter(text, fileName, listFields = new Set()) {
  const match = text.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?([\s\S]*)$/)
  if (!match) {
    throw new Error(`generate-rfds: ${fileName} is missing YAML front matter`)
  }

  const rawFrontMatter = match[1]
  const body = match[2]
  const fields = {}

  let activeListKey = undefined

  for (const line of rawFrontMatter.split(/\r?\n/)) {
    const trimmedLine = line.trim()
    if (trimmedLine.length === 0 || trimmedLine.startsWith('#')) {
      continue
    }

    const listItemMatch = line.match(/^\s+-\s+(.*)$/)
    if (listItemMatch && activeListKey !== undefined) {
      const parsedItem = parseYamlScalar(listItemMatch[1])
      if (parsedItem.length > 0) {
        fields[activeListKey].push(parsedItem)
      }
      continue
    }

    const keyMatch = line.match(/^([a-zA-Z0-9_]+):(.*)$/)
    if (!keyMatch) {
      throw new Error(`generate-rfds: unexpected front matter line in ${fileName}: ${line}`)
    }

    const key = keyMatch[1]
    const rawValue = keyMatch[2].trim()

    if (listFields.has(key)) {
      if (rawValue.length === 0) {
        fields[key] = []
        activeListKey = key
      } else if (rawValue.startsWith('[') && rawValue.endsWith(']')) {
        fields[key] = parseInlineArray(rawValue)
        activeListKey = undefined
      } else {
        fields[key] = [parseYamlScalar(rawValue)]
        activeListKey = undefined
      }
    } else {
      fields[key] = parseYamlScalar(rawValue)
      activeListKey = undefined
    }
  }

  return { fields, body }
}

function parseReadmeCategories(readmeText) {
  const categoryOrder = []
  const categoryByFile = new Map()
  let inIndex = false
  let currentCategory = undefined

  for (const line of readmeText.split(/\r?\n/)) {
    if (/^##\s+Index\s*$/.test(line)) {
      inIndex = true
      continue
    }
    if (inIndex && /^##\s+/.test(line)) {
      break
    }
    if (!inIndex) {
      continue
    }
    const headingMatch = line.match(/^###\s+(.+?)\s*$/)
    if (headingMatch) {
      currentCategory = headingMatch[1]
      if (!categoryOrder.includes(currentCategory)) {
        categoryOrder.push(currentCategory)
      }
      continue
    }
    if (currentCategory !== undefined) {
      const rowMatch = line.match(/^\|\s*\[D\d+\]\(([^)]+)\)\s*\|/)
      if (rowMatch) {
        categoryByFile.set(rowMatch[1].trim(), currentCategory)
      }
    }
  }

  return { categoryOrder, categoryByFile }
}

function deduplicateIds(values) {
  const seen = new Set()
  const result = []
  for (const raw of values) {
    const normalized = normalizeDecisionId(raw)
    if (normalized.length > 0 && !seen.has(normalized)) {
      seen.add(normalized)
      result.push(normalized)
    }
  }
  return result
}

function stripLeadingH1(body) {
  const lines = body.split(/\r?\n/)
  let index = 0
  while (index < lines.length && lines[index].trim().length === 0) {
    index += 1
  }
  if (index < lines.length && /^#\s+/.test(lines[index])) {
    index += 1
    while (index < lines.length && lines[index].trim().length === 0) {
      index += 1
    }
  }
  return lines.slice(index).join('\n')
}

function stripMarkdownToPlainText(text) {
  return text
    .replace(/`([^`]+)`/g, '$1')
    .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
    .replace(/\*\*([^*]+)\*\*/g, '$1')
    .replace(/\*([^*]+)\*/g, '$1')
    .replace(/~~([^~]+)~~/g, '$1')
    .replace(/\s+/g, ' ')
    .trim()
}

function estimateReadingMinutes(parts) {
  const combined = stripMarkdownToPlainText(parts.join(' '))
  const words = combined.split(/\s+/).filter(token => token.length > 0).length
  return Math.max(1, Math.round(words / 220))
}

function replaceBrandPlaceholder(text) {
  return text.replaceAll('{brand}', BRAND_NAME_PLACEHOLDER)
}

function slugifyHeading(text, seenSlugs) {
  const base = stripMarkdownToPlainText(text)
    .toLowerCase()
    .replace(/[^a-z0-9\s-]/g, '')
    .trim()
    .replace(/\s+/g, '-')
    .replace(/-+/g, '-')
  const clean = base.length > 0 ? base : 'section'
  const count = seenSlugs.get(clean) ?? 0
  seenSlugs.set(clean, count + 1)
  return count === 0 ? clean : `${clean}-${count + 1}`
}

function rewriteHref(rawHref, fileToId, publishedIds) {
  const href = rawHref.trim()
  if (href.length === 0) {
    return undefined
  }

  if (href.startsWith('#')) {
    return { href, isExternal: false, isInternalRfd: false }
  }

  if (/^https?:\/\//i.test(href)) {
    return { href, isExternal: true, isInternalRfd: false }
  }

  if (/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(href)) {
    return undefined
  }

  const hashIndex = href.indexOf('#')
  const pathPart = hashIndex >= 0 ? href.slice(0, hashIndex) : href
  const fragment = hashIndex >= 0 ? href.slice(hashIndex) : ''

  // Direct internal RFD link: /rfds/D18
  const internalRfdMatch = pathPart.match(/^\/rfds\/([dD]0*\d+)$/)
  if (internalRfdMatch) {
    const normalized = normalizeDecisionId(internalRfdMatch[1])
    if (publishedIds.has(normalized)) {
      return { href: `/rfds/${normalized}${fragment}`, isExternal: false, isInternalRfd: true }
    }
    return undefined
  }

  // Raw decision file link: D116-backup-design.md, decisions/D116-backup-design.md, ../decisions/D116-backup-design.md
  const decisionMatch = pathPart.match(/^(?:(?:\.\.\/)*decisions\/|\.\/)?(D\d+[^/]*\.md)$/)
  if (decisionMatch) {
    const targetFile = decisionMatch[1]
    const resolvedId = fileToId.get(targetFile)
    if (resolvedId !== undefined && publishedIds.has(resolvedId)) {
      return { href: `/rfds/${resolvedId}${fragment}`, isExternal: false, isInternalRfd: true }
    }
    return {
      href: `${REPO_URL_PLACEHOLDER}/blob/main/decisions/${targetFile}${fragment}`,
      isExternal: true,
      isInternalRfd: false,
    }
  }

  // Repo-relative paths (e.g. specs/07-from-source-base.md, ../specs/07-from-source-base.md)
  const cleanedRelative = pathPart.replace(/^(?:\.\.\/)+/, '').replace(/^\.\//, '')
  const normalizedRepoPath = posix.normalize(cleanedRelative)
  if (!normalizedRepoPath.startsWith('..') && normalizedRepoPath !== '.') {
    const cleanPath = normalizedRepoPath.replace(/^\/+/, '')
    const isDirectory = pathPart.endsWith('/')
    const gitMode = isDirectory ? 'tree' : 'blob'
    return {
      href: `${REPO_URL_PLACEHOLDER}/${gitMode}/main/${cleanPath}${fragment}`,
      isExternal: true,
      isInternalRfd: false,
    }
  }

  return undefined
}

function renderInline(text, fileToId, publishedIds) {
  const tokens = []
  const placeholder = index => `\u0000T${index}\u0000`

  let working = text.replace(/(``+)([\s\S]*?)\1|`([^`\n]+)`/g, (_match, _multiTick, multiCode, singleCode) => {
    const code = multiCode !== undefined ? multiCode.trim() : singleCode
    const tokenIndex = tokens.length
    tokens.push(`<code>${escapeHtml(code)}</code>`)
    return placeholder(tokenIndex)
  })

  let linkResult = ''
  let cursor = 0
  while (cursor < working.length) {
    const openBracket = working.indexOf('[', cursor)
    if (openBracket === -1) {
      linkResult += working.slice(cursor)
      break
    }

    let closeBracket = -1
    let depth = 0
    for (let i = openBracket; i < working.length; i += 1) {
      if (working[i] === '[') {
        depth += 1
      } else if (working[i] === ']') {
        depth -= 1
        if (depth === 0) {
          closeBracket = i
          break
        }
      }
    }

    if (closeBracket === -1 || working[closeBracket + 1] !== '(') {
      linkResult += working.slice(cursor, openBracket + 1)
      cursor = openBracket + 1
      continue
    }

    let closeParen = -1
    let parenDepth = 0
    for (let i = closeBracket + 1; i < working.length; i += 1) {
      if (working[i] === '(') {
        parenDepth += 1
      } else if (working[i] === ')') {
        parenDepth -= 1
        if (parenDepth === 0) {
          closeParen = i
          break
        }
      }
    }

    if (closeParen === -1) {
      linkResult += working.slice(cursor, openBracket + 1)
      cursor = openBracket + 1
      continue
    }

    linkResult += working.slice(cursor, openBracket)
    const rawLabel = working.slice(openBracket + 1, closeBracket)
    const rawHref = working.slice(closeBracket + 2, closeParen)
    const renderedLabel = formatTextRuns(escapeHtml(rawLabel), tokens)
    const rewritten = rewriteHref(rawHref, fileToId, publishedIds)

    const tokenIndex = tokens.length
    if (rewritten === undefined) {
      tokens.push(renderedLabel)
    } else if (rewritten.isExternal) {
      tokens.push(
        `<a href="${escapeHtml(rewritten.href)}" target="_blank" rel="noreferrer">${renderedLabel}</a>`,
      )
    } else if (rewritten.isInternalRfd) {
      const safeHref = escapeHtml(rewritten.href)
      tokens.push(`<a href="${safeHref}" data-rfd-link="${safeHref}">${renderedLabel}</a>`)
    } else {
      tokens.push(`<a href="${escapeHtml(rewritten.href)}">${renderedLabel}</a>`)
    }

    linkResult += placeholder(tokenIndex)
    cursor = closeParen + 1
  }

  const escaped = escapeHtml(linkResult)
  return formatTextRuns(escaped, tokens)
}

function formatTextRuns(escapedText, tokens) {
  let out = escapedText
  out = out.replace(/\*\*([^\n*](?:[\s\S]*?[^\n*])?)\*\*/g, '<strong>$1</strong>')
  out = out.replace(/~~([^\n~](?:[\s\S]*?[^\n~])?)~~/g, '<del>$1</del>')
  out = out.replace(/\*([^\s*](?:[^*\n]*?[^\s*])?)\*/g, '<em>$1</em>')
  out = out.replace(/(^|[\s([{"'])_([^\s_](?:[^_\n]*?[^\s_])?)_(?=$|[\s.,;:!?)}\]"'])/g, '$1<em>$2</em>')

  let previous = ''
  while (out !== previous) {
    previous = out
    out = out.replace(/\u0000T(\d+)\u0000/g, (_m, idx) => tokens[Number(idx)] ?? '')
  }

  return out
}

function splitTableRow(line) {
  const trimmed = line.trim().replace(/^\|/, '').replace(/\|$/, '')
  const cells = []
  let current = ''
  let inCode = false
  for (let i = 0; i < trimmed.length; i += 1) {
    const ch = trimmed[i]
    if (ch === '`') {
      inCode = !inCode
      current += ch
    } else if (ch === '\\' && trimmed[i + 1] === '|') {
      current += '|'
      i += 1
    } else if (ch === '|' && !inCode) {
      cells.push(current.trim())
      current = ''
    } else {
      current += ch
    }
  }
  cells.push(current.trim())
  return cells
}

function parseTableSeparator(line) {
  const trimmed = line.trim()
  if (!trimmed.includes('|') || !trimmed.includes('-')) {
    return undefined
  }
  const cells = splitTableRow(trimmed)
  if (cells.length === 0) {
    return undefined
  }
  const alignments = []
  for (const cell of cells) {
    if (!/^:?-{3,}:?$/.test(cell)) {
      return undefined
    }
    if (cell.startsWith(':') && cell.endsWith(':')) {
      alignments.push('center')
    } else if (cell.endsWith(':')) {
      alignments.push('right')
    } else {
      alignments.push('left')
    }
  }
  return alignments
}

function isBlockStart(lines, index) {
  const line = lines[index]
  const trimmed = line.trim()
  if (trimmed.length === 0) {
    return true
  }
  if (/^```/.test(trimmed)) {
    return true
  }
  if (/^#{1,6}\s+/.test(trimmed)) {
    return true
  }
  if (/^(-{3,}|\*{3,}|_{3,})$/.test(trimmed)) {
    return true
  }
  if (/^>\s?/.test(trimmed)) {
    return true
  }
  if (/^(\s*)([-*+]|(\d+)\.)\s+/.test(line)) {
    return true
  }
  if (trimmed.startsWith('|') && index + 1 < lines.length && parseTableSeparator(lines[index + 1]) !== undefined) {
    return true
  }
  return false
}

function parseListBlock(lines, startIndex, baseIndent, fileToId, publishedIds) {
  const firstMatch = lines[startIndex].match(/^(\s*)([-*+]|(\d+)\.)\s+(.*)$/)
  if (!firstMatch) {
    return { html: '', nextIndex: startIndex }
  }

  const isOrdered = firstMatch[3] !== undefined
  const startAttr = isOrdered && firstMatch[3] !== '1' ? ` start="${Number.parseInt(firstMatch[3], 10)}"` : ''
  const tag = isOrdered ? 'ol' : 'ul'
  const items = []
  let i = startIndex

  while (i < lines.length) {
    const line = lines[i]
    if (line.trim().length === 0) {
      let peek = i + 1
      while (peek < lines.length && lines[peek].trim().length === 0) {
        peek += 1
      }
      if (peek >= lines.length) {
        i = peek
        break
      }
      const nextItemMatch = lines[peek].match(/^(\s*)([-*+]|(\d+)\.)\s+/)
      if (nextItemMatch && nextItemMatch[1].length === baseIndent && (nextItemMatch[3] !== undefined) === isOrdered) {
        i = peek
        continue
      }
      break
    }

    const itemMatch = line.match(/^(\s*)([-*+]|(\d+)\.)\s+(.*)$/)
    if (!itemMatch) {
      break
    }

    const indent = itemMatch[1].length
    const itemOrdered = itemMatch[3] !== undefined
    if (indent < baseIndent || (indent === baseIndent && itemOrdered !== isOrdered)) {
      break
    }

    if (indent > baseIndent) {
      const nested = parseListBlock(lines, i, indent, fileToId, publishedIds)
      if (items.length > 0) {
        items[items.length - 1].nestedHtml.push(nested.html)
      }
      i = nested.nextIndex
      continue
    }

    const textLines = [itemMatch[4].trim()]
    const nestedHtml = []
    i += 1

    while (i < lines.length) {
      const nextLine = lines[i]
      if (nextLine.trim().length === 0) {
        break
      }
      const nextListMatch = nextLine.match(/^(\s*)([-*+]|(\d+)\.)\s+/)
      if (nextListMatch) {
        if (nextListMatch[1].length > baseIndent) {
          const nested = parseListBlock(lines, i, nextListMatch[1].length, fileToId, publishedIds)
          nestedHtml.push(nested.html)
          i = nested.nextIndex
          continue
        }
        break
      }
      const leadingSpaces = nextLine.match(/^(\s*)/)[1].length
      if (leadingSpaces > baseIndent) {
        textLines.push(nextLine.trim())
        i += 1
        continue
      }
      break
    }

    items.push({ text: textLines.join(' '), nestedHtml })
  }

  const renderedItems = items
    .map(item => `<li>${renderInline(item.text, fileToId, publishedIds)}${item.nestedHtml.join('')}</li>`)
    .join('')

  return { html: `<${tag}${startAttr}>${renderedItems}</${tag}>`, nextIndex: i }
}

function renderMarkdownBlocks(markdown, fileToId, publishedIds, seenSlugs, headings) {
  const lines = markdown.split(/\r?\n/)
  const htmlParts = []
  let i = 0

  while (i < lines.length) {
    const line = lines[i]
    const trimmed = line.trim()

    if (trimmed.length === 0) {
      i += 1
      continue
    }

    const fenceMatch = trimmed.match(/^```([a-zA-Z0-9_-]*)\s*$/)
    if (fenceMatch) {
      const lang = fenceMatch[1]
      const codeLines = []
      i += 1
      while (i < lines.length && !/^```\s*$/.test(lines[i].trim())) {
        codeLines.push(lines[i])
        i += 1
      }
      if (i < lines.length) {
        i += 1
      }
      const langAttr = lang.length > 0 ? ` data-lang="${escapeHtml(lang)}"` : ''
      htmlParts.push(`<pre${langAttr}><code>${escapeHtml(codeLines.join('\n'))}</code></pre>`)
      continue
    }

    const headingMatch = trimmed.match(/^(#{1,6})\s+(.+?)\s*$/)
    if (headingMatch) {
      const level = Math.min(Math.max(headingMatch[1].length, 2), 6)
      const content = headingMatch[2]
      const slug = slugifyHeading(content, seenSlugs)
      headings.push({ slug, title: replaceBrandPlaceholder(stripMarkdownToPlainText(content)), level })
      htmlParts.push(`<h${level} id="${escapeHtml(slug)}">${renderInline(content, fileToId, publishedIds)}</h${level}>`)
      i += 1
      continue
    }

    if (/^(-{3,}|\*{3,}|_{3,})$/.test(trimmed)) {
      htmlParts.push('<hr />')
      i += 1
      continue
    }

    if (trimmed.startsWith('|') && i + 1 < lines.length) {
      const alignments = parseTableSeparator(lines[i + 1])
      if (alignments !== undefined) {
        const headers = splitTableRow(trimmed)
        i += 2
        const rows = []
        while (i < lines.length && lines[i].trim().startsWith('|')) {
          rows.push(splitTableRow(lines[i]))
          i += 1
        }
        const theadCells = headers
          .map((cell, colIndex) => {
            const align = alignments[colIndex]
            const alignAttr = align && align !== 'left' ? ` data-align="${align}"` : ''
            return `<th${alignAttr}>${renderInline(cell, fileToId, publishedIds)}</th>`
          })
          .join('')
        const tbodyRows = rows
          .map(row => {
            const cells = headers
              .map((_, colIndex) => {
                const align = alignments[colIndex]
                const alignAttr = align && align !== 'left' ? ` data-align="${align}"` : ''
                const label = escapeHtml(stripMarkdownToPlainText(headers[colIndex]))
                return `<td${alignAttr} data-label="${label}">${renderInline(row[colIndex] ?? '', fileToId, publishedIds)}</td>`
              })
              .join('')
            return `<tr>${cells}</tr>`
          })
          .join('')
        htmlParts.push(
          `<div class="rfd-table-wrap"><table><thead><tr>${theadCells}</tr></thead><tbody>${tbodyRows}</tbody></table></div>`,
        )
        continue
      }
    }

    if (/^>\s?/.test(trimmed)) {
      const quoteLines = []
      while (i < lines.length && /^>\s?/.test(lines[i].trim())) {
        quoteLines.push(lines[i].trim().replace(/^>\s?/, ''))
        i += 1
      }
      const innerHtml = renderMarkdownBlocks(quoteLines.join('\n'), fileToId, publishedIds, seenSlugs, headings)
      htmlParts.push(`<blockquote>${innerHtml}</blockquote>`)
      continue
    }

    const listMatch = line.match(/^(\s*)([-*+]|(\d+)\.)\s+/)
    if (listMatch) {
      const parsed = parseListBlock(lines, i, listMatch[1].length, fileToId, publishedIds)
      htmlParts.push(parsed.html)
      i = parsed.nextIndex
      continue
    }

    const paraLines = [trimmed]
    i += 1
    while (i < lines.length && !isBlockStart(lines, i)) {
      paraLines.push(lines[i].trim())
      i += 1
    }
    htmlParts.push(`<p>${renderInline(paraLines.join(' '), fileToId, publishedIds)}</p>`)
  }

  return htmlParts.join('\n')
}

export function loadRawDecisions() {
  const readmeText = readFileSync(resolve(decisionsDir, 'README.md'), 'utf8')
  const { categoryOrder, categoryByFile } = parseReadmeCategories(readmeText)

  const fileNames = readdirSync(decisionsDir)
    .filter(name => /^D\d+.*\.md$/.test(name))
    .sort()

  const decisionsById = new Map()
  const fileToId = new Map()
  const rawListFields = new Set(['supersedes', 'superseded_by', 'refines', 'refined_by', 'specs'])

  for (const fileName of fileNames) {
    const filePath = resolve(decisionsDir, fileName)
    const raw = readFileSync(filePath, 'utf8')
    const { fields } = parseFrontMatter(raw, fileName, rawListFields)

    if (!fields.id || !fields.title || !fields.status || !fields.date) {
      throw new Error(`generate-rfds: ${fileName} is missing required front matter (id, title, status, date)`)
    }

    const id = normalizeDecisionId(fields.id)
    if (decisionsById.has(id)) {
      throw new Error(`generate-rfds: duplicate decision id "${id}" in ${fileName}`)
    }

    const number = decisionNumber(id)
    const rawStatus = fields.status.toLowerCase()
    const status = VALID_STATUSES.has(rawStatus) ? rawStatus : 'decided'
    const slug = fileName.replace(/\.md$/, '')
    const category = categoryByFile.get(fileName) ?? FALLBACK_CATEGORY
    const sourceHash = computeSourceHash(filePath)

    fileToId.set(fileName, id)
    decisionsById.set(id, {
      id,
      number,
      slug,
      fileName,
      rawTitle: fields.title,
      status,
      date: fields.date,
      category,
      sourceHash,
      supersedes: deduplicateIds(fields.supersedes ?? []),
      supersededBy: deduplicateIds(fields.superseded_by ?? []),
      refines: deduplicateIds(fields.refines ?? []),
      refinedBy: deduplicateIds(fields.refined_by ?? []),
      specs: (fields.specs ?? []).map(spec => spec.replace(/^\.?\//, '')),
    })
  }

  return {
    decisionsById,
    fileToId,
    categoryOrder,
    rawTotal: decisionsById.size,
  }
}

export function loadCuratedRfds() {
  if (!existsSync(curatedRfdsDir)) {
    return []
  }

  const fileNames = readdirSync(curatedRfdsDir)
    .filter(name => /^D\d+.*\.md$/.test(name))
    .sort()

  const curated = []
  for (const fileName of fileNames) {
    const filePath = resolve(curatedRfdsDir, fileName)
    const raw = readFileSync(filePath, 'utf8')
    const { fields, body } = parseFrontMatter(raw, fileName)

    const id = fields.id ? normalizeDecisionId(fields.id) : ''
    const visibility = (fields.visibility ?? '').toLowerCase()
    const parsedReadingMinutes =
      fields.readingMinutes !== undefined && fields.readingMinutes.length > 0
        ? Number.parseInt(fields.readingMinutes, 10)
        : undefined

    curated.push({
      fileName,
      filePath,
      id,
      visibility,
      sourceHash: fields.sourceHash ?? '',
      title: fields.title ?? '',
      tldr: fields.tldr ?? '',
      whyItMatters: fields.whyItMatters ?? '',
      keyTradeoff: fields.keyTradeoff ?? '',
      readingMinutes:
        parsedReadingMinutes !== undefined && Number.isFinite(parsedReadingMinutes) && parsedReadingMinutes > 0
          ? parsedReadingMinutes
          : undefined,
      body,
    })
  }

  return curated
}

function writeIfChanged(filePath, nextContent) {
  try {
    const existing = readFileSync(filePath, 'utf8')
    if (existing === nextContent) {
      return false
    }
  } catch {
    // File does not exist yet.
  }
  writeFileSync(filePath, nextContent, 'utf8')
  return true
}

export function generateRfds() {
  const { decisionsById, fileToId, categoryOrder, rawTotal } = loadRawDecisions()
  const curatedEntries = loadCuratedRfds()

  const publishedCurated = []
  const seenCuratedIds = new Set()

  for (const curated of curatedEntries) {
    if (!curated.id) {
      throw new Error(`generate-rfds: ${curated.fileName} is missing required front matter field "id"`)
    }
    if (!VALID_VISIBILITIES.has(curated.visibility)) {
      throw new Error(
        `generate-rfds: ${curated.fileName} has invalid visibility "${curated.visibility}" (expected featured, public, or internal)`,
      )
    }
    if (seenCuratedIds.has(curated.id)) {
      throw new Error(`generate-rfds: duplicate curated RFD id "${curated.id}" in ${curated.fileName}`)
    }
    seenCuratedIds.add(curated.id)

    if (curated.visibility === 'internal') {
      continue
    }

    const rawDecision = decisionsById.get(curated.id)
    if (rawDecision === undefined) {
      throw new Error(
        `generate-rfds: curated file ${curated.fileName} references "${curated.id}", which does not exist in decisions/`,
      )
    }

    if (!curated.title || !curated.tldr || !curated.whyItMatters || !curated.keyTradeoff) {
      throw new Error(
        `generate-rfds: ${curated.fileName} must define title, tldr, whyItMatters, and keyTradeoff`,
      )
    }

    publishedCurated.push({ curated, raw: rawDecision })
  }

  publishedCurated.sort((a, b) => a.raw.number - b.raw.number)

  const publishedIds = new Set(publishedCurated.map(item => item.raw.id))
  const usedCategories = new Set(publishedCurated.map(item => item.raw.category))
  const categories = categoryOrder.filter(cat => usedCategories.has(cat))
  if (usedCategories.has(FALLBACK_CATEGORY) && !categories.includes(FALLBACK_CATEGORY)) {
    categories.push(FALLBACK_CATEGORY)
  }

  mkdirSync(generatedRfdsDir, { recursive: true })

  const indexEntries = []
  const unpublishedFiles = {}
  const counts = {
    total: publishedCurated.length,
    featured: 0,
    decided: 0,
    refined: 0,
    superseded: 0,
    reversed: 0,
  }
  const expectedFiles = new Set()
  let writtenFiles = 0

  for (const { curated, raw } of publishedCurated) {
    counts[raw.status] += 1
    const isFeatured = curated.visibility === 'featured'
    if (isFeatured) {
      counts.featured += 1
    }

    for (const relatedId of [
      ...raw.supersedes,
      ...raw.supersededBy,
      ...raw.refines,
      ...raw.refinedBy,
    ]) {
      if (!publishedIds.has(relatedId)) {
        const targetRaw = decisionsById.get(relatedId)
        if (targetRaw !== undefined) {
          unpublishedFiles[relatedId] = targetRaw.fileName
        }
      }
    }

    const bodyWithoutH1 = stripLeadingH1(curated.body)
    const readingMinutes =
      curated.readingMinutes ??
      estimateReadingMinutes([curated.tldr, curated.whyItMatters, curated.keyTradeoff, bodyWithoutH1])
    const headings = []
    const html = replaceBrandPlaceholder(
      renderMarkdownBlocks(bodyWithoutH1, fileToId, publishedIds, new Map(), headings),
    )
    // Only links that the renderer resolved to a published edition count as citations.
    const citations = new Set(Array.from(html.matchAll(/data-rfd-link="\/rfds\/(D\d+)/g), match => match[1]))

    const title = replaceBrandPlaceholder(curated.title)
    const tldr = replaceBrandPlaceholder(curated.tldr)
    const whyItMatters = replaceBrandPlaceholder(curated.whyItMatters)
    const keyTradeoff = replaceBrandPlaceholder(curated.keyTradeoff)

    indexEntries.push({
      id: raw.id,
      number: raw.number,
      slug: raw.slug,
      fileName: raw.fileName,
      visibility: curated.visibility,
      isFeatured,
      title,
      tldr,
      whyItMatters,
      keyTradeoff,
      readingMinutes,
      status: raw.status,
      date: raw.date,
      category: raw.category,
      summary: tldr,
      rawSourceUrl: `${REPO_URL_PLACEHOLDER}/blob/main/decisions/${raw.fileName}`,
      citations: Array.from(citations),
      supersedes: raw.supersedes,
      supersededBy: raw.supersededBy,
      refines: raw.refines,
      refinedBy: raw.refinedBy,
      specs: raw.specs,
    })

    const detailFileName = `${raw.id}.ts`
    expectedFiles.add(detailFileName)
    const detailSource = [
      '// Generated by web/scripts/generate-rfds.mjs — do not edit.',
      `export const html: string = ${JSON.stringify(html)}`,
      `export const headings = ${JSON.stringify(headings)} as const`,
      '',
    ].join('\n')

    if (writeIfChanged(resolve(generatedRfdsDir, detailFileName), detailSource)) {
      writtenFiles += 1
    }
  }

  for (const existing of readdirSync(generatedRfdsDir)) {
    if (existing.endsWith('.ts') && !expectedFiles.has(existing)) {
      unlinkSync(resolve(generatedRfdsDir, existing))
      writtenFiles += 1
    }
  }

  const indexSource = [
    '// Generated by web/scripts/generate-rfds.mjs — do not edit.',
    "export type RfdStatus = 'decided' | 'refined' | 'superseded' | 'reversed'",
    "export type RfdVisibility = 'featured' | 'public'",
    '',
    'export interface RfdMeta {',
    '  readonly id: string',
    '  readonly number: number',
    '  readonly slug: string',
    '  readonly fileName: string',
    '  readonly visibility: RfdVisibility',
    '  readonly isFeatured: boolean',
    '  readonly title: string',
    '  readonly tldr: string',
    '  readonly whyItMatters: string',
    '  readonly keyTradeoff: string',
    '  readonly readingMinutes: number',
    '  readonly status: RfdStatus',
    '  readonly date: string',
    '  readonly category: string',
    '  readonly summary: string',
    '  readonly rawSourceUrl: string',
    '  readonly citations: readonly string[]',
    '  readonly supersedes: readonly string[]',
    '  readonly supersededBy: readonly string[]',
    '  readonly refines: readonly string[]',
    '  readonly refinedBy: readonly string[]',
    '  readonly specs: readonly string[]',
    '}',
    '',
    'export interface RfdStatusCounts {',
    '  readonly total: number',
    '  readonly featured: number',
    '  readonly decided: number',
    '  readonly refined: number',
    '  readonly superseded: number',
    '  readonly reversed: number',
    '}',
    '',
    `export const RFD_REPO_URL_PLACEHOLDER = ${JSON.stringify(REPO_URL_PLACEHOLDER)}`,
    `export const RFD_BRAND_NAME_PLACEHOLDER = ${JSON.stringify(BRAND_NAME_PLACEHOLDER)}`,
    `export const RFD_RAW_TOTAL = ${rawTotal}`,
    '',
    `export const RFD_CATEGORIES: readonly string[] = ${JSON.stringify(categories)}`,
    '',
    `export const RFD_COUNTS: RfdStatusCounts = ${JSON.stringify(counts)}`,
    '',
    `export const RFD_UNPUBLISHED_FILES: Readonly<Record<string, string>> = ${JSON.stringify(unpublishedFiles)}`,
    '',
    `export const RFD_INDEX: readonly RfdMeta[] = ${JSON.stringify(indexEntries)}`,
    '',
  ].join('\n')

  if (writeIfChanged(resolve(generatedDir, 'rfdIndex.ts'), indexSource)) {
    writtenFiles += 1
  }

  return {
    total: publishedCurated.length,
    featured: counts.featured,
    rawTotal,
    categories: categories.length,
    counts,
    writtenFiles,
  }
}

const isDirectRun =
  process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href

if (isDirectRun) {
  const result = generateRfds()
  console.log(
    `generate-rfds: ${result.total} curated public RFDs (${result.featured} featured, from ${result.rawTotal} raw records) ` +
      `across ${result.categories} categories (decided: ${result.counts.decided}, refined: ${result.counts.refined}, ` +
      `superseded: ${result.counts.superseded}, reversed: ${result.counts.reversed}; ` +
      `updated ${result.writtenFiles} file(s))`,
  )
}
