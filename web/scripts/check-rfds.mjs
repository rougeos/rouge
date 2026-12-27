// Validates curated public RFD editions under web/src/content/rfds/:
// 1. Every curated RFD maps to a real raw decision record in ../decisions/
// 2. sourceHash matches the current SHA-256 prefix of ../decisions/D*.md (drift detection)
// 3. External-readability hygiene lint (no raw task/question IDs, internal jargon, local paths, or hardcoded brand)
// 4. Every internal /rfds/D... link points to another published curated RFD (zero broken links)
// Run from web/: `npm run check:rfds`
import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import {
  decisionsDir,
  loadCuratedRfds,
  loadRawDecisions,
  normalizeDecisionId,
} from './generate-rfds.mjs'

const VALID_VISIBILITIES = new Set(['featured', 'public', 'internal'])
const HASH_PATTERN = /^[0-9a-f]{12}$/

const HYGIENE_RULES = [
  {
    name: 'raw task ID',
    pattern: /\bT\d{2,}\b/g,
    hint: 'Remove internal board task IDs (T###) from public RFD copy.',
  },
  {
    name: 'raw open-question ID',
    pattern: /\bQ\d{2,}\b/g,
    hint: 'Remove internal open-question IDs (Q###) from public RFD copy.',
  },
  {
    name: 'internal "reference app" phrasing',
    pattern: /\bthe reference app\b/gi,
    hint: 'Rewrite without internal "the reference app" phrasing.',
  },
  {
    name: 'internal "orchestrator" role label',
    pattern: /\bthe orchestrator\b/gi,
    hint: 'Remove internal role jargon ("the orchestrator").',
  },
  {
    name: 'internal "delegated agent" role label',
    pattern: /\bdelegated agents?\b/gi,
    hint: 'Remove internal workflow wording ("delegated agent").',
  },
  {
    name: 'internal "the owner" role label',
    pattern: /\bthe owner\b/gi,
    hint: 'Use plain project voice ("we") instead of internal "the owner".',
  },
  {
    name: 'internal coordinator role label',
    pattern: /\b(?:os|kit|apps|branding|mac|area)\s+coordinator\b/gi,
    hint: 'Remove internal coordinator role labels from public copy.',
  },
  {
    name: 'local machine path',
    pattern: /(?:\/Users\/|\/home\/|[A-Za-z]:\\Users\\)/g,
    hint: 'Never include local filesystem paths.',
  },
  {
    name: 'hardcoded brand name ("Rouge")',
    pattern: /\bRouge\b/gi,
    hint: 'Use the {brand} placeholder instead of hardcoding "Rouge".',
  },
]

function stripCodeFromMarkdown(markdown) {
  // Remove fenced code blocks first, then inline code spans, so we don't flag code snippets for links.
  const withoutFences = markdown.replace(/```[\s\S]*?```/g, '')
  return withoutFences.replace(/(``+)[\s\S]*?\1|`[^`\n]+`/g, '')
}

function extractMarkdownLinks(markdown) {
  const cleaned = stripCodeFromMarkdown(markdown)
  const links = []
  const linkRe = /\[([^\]]+)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g
  let match
  while ((match = linkRe.exec(cleaned)) !== null) {
    links.push({ label: match[1], href: match[2] })
  }
  return links
}

function runCheck() {
  const { decisionsById } = loadRawDecisions()
  const curatedEntries = loadCuratedRfds()
  const errors = []

  if (curatedEntries.length === 0) {
    errors.push('No curated RFD files found in web/src/content/rfds/.')
  }

  const seenIds = new Set()
  const publishedIds = new Set()

  for (const entry of curatedEntries) {
    if (!entry.id) {
      errors.push(`${entry.fileName}: missing required front matter field "id".`)
      continue
    }
    if (seenIds.has(entry.id)) {
      errors.push(`${entry.fileName}: duplicate curated RFD id "${entry.id}".`)
    }
    seenIds.add(entry.id)

    if (!VALID_VISIBILITIES.has(entry.visibility)) {
      errors.push(
        `${entry.fileName}: invalid visibility "${entry.visibility}" (expected featured, public, or internal).`,
      )
    } else if (entry.visibility === 'featured' || entry.visibility === 'public') {
      publishedIds.add(entry.id)
    }
  }

  let checkedPublished = 0
  let checkedFeatured = 0

  for (const entry of curatedEntries) {
    if (!entry.id) {
      continue
    }

    const raw = decisionsById.get(entry.id)
    if (raw === undefined) {
      errors.push(`${entry.fileName}: decision "${entry.id}" does not exist in decisions/.`)
      continue
    }

    // Drift detection against raw decisions/D*.md
    if (!HASH_PATTERN.test(entry.sourceHash)) {
      errors.push(
        `${entry.fileName}: invalid or missing sourceHash "${entry.sourceHash}" ` +
          `(expected current hash "${raw.sourceHash}" for decisions/${raw.fileName}).`,
      )
    } else if (entry.sourceHash !== raw.sourceHash) {
      errors.push(
        `${entry.fileName}: sourceHash drift detected for ${entry.id} (decisions/${raw.fileName}). ` +
          `Recorded "${entry.sourceHash}", current "${raw.sourceHash}". ` +
          `Review changes in decisions/${raw.fileName}, update the public edition, and refresh sourceHash.`,
      )
    }

    if (entry.visibility === 'internal') {
      continue
    }

    checkedPublished += 1
    if (entry.visibility === 'featured') {
      checkedFeatured += 1
    }

    for (const [fieldName, fieldValue] of [
      ['title', entry.title],
      ['summary', entry.summary],
      ['tldr', entry.tldr],
      ['whyItMatters', entry.whyItMatters],
      ['keyTradeoff', entry.keyTradeoff],
    ]) {
      if (fieldValue.trim().length === 0) {
        errors.push(`${entry.fileName}: missing required front matter field "${fieldName}".`)
      }
    }

    if (entry.body.trim().length === 0) {
      errors.push(`${entry.fileName}: markdown body is empty.`)
    }

    // Hygiene lint across public fields + body
    const inspectTargets = [
      ['title', entry.title],
      ['summary', entry.summary],
      ['tldr', entry.tldr],
      ['whyItMatters', entry.whyItMatters],
      ['keyTradeoff', entry.keyTradeoff],
      ['body', entry.body],
    ]

    for (const [fieldName, text] of inspectTargets) {
      for (const rule of HYGIENE_RULES) {
        const matches = [...text.matchAll(rule.pattern)].map(m => m[0])
        if (matches.length > 0) {
          const unique = [...new Set(matches)].join(', ')
          errors.push(
            `${entry.fileName} (${fieldName}): found ${rule.name} [${unique}]. ${rule.hint}`,
          )
        }
      }
    }

    // Link integrity check
    for (const link of extractMarkdownLinks(entry.body)) {
      const pathPart = link.href.split('#')[0]

      if (pathPart.startsWith('/rfds/')) {
        const targetMatch = pathPart.match(/^\/rfds\/([dD]0*\d+)$/)
        if (!targetMatch) {
          errors.push(
            `${entry.fileName}: malformed internal RFD link "${link.href}" (expected /rfds/D<number>).`,
          )
          continue
        }
        const targetId = normalizeDecisionId(targetMatch[1])
        if (!publishedIds.has(targetId)) {
          errors.push(
            `${entry.fileName}: internal link "${link.href}" points to "${targetId}", which is not a published curated RFD. ` +
              `Either curate ${targetId} or link to decisions/<file>.md on GitHub.`,
          )
        }
        continue
      }

      const rawDecisionMatch = pathPart.match(/^(?:(?:\.\.\/)*decisions\/|\.\/)?(D\d+[^/]*\.md)$/)
      if (rawDecisionMatch) {
        const targetFile = rawDecisionMatch[1]
        if (!existsSync(resolve(decisionsDir, targetFile))) {
          errors.push(
            `${entry.fileName}: decision link "${link.href}" points to missing file decisions/${targetFile}.`,
          )
        }
      }
    }
  }

  if (errors.length > 0) {
    console.error(`check-rfds: FAILED with ${errors.length} error(s):\n`)
    for (const err of errors) {
      console.error(`  - ${err}`)
    }
    process.exit(1)
  }

  console.log(
    `check-rfds: OK (${checkedPublished} published RFDs: ${checkedFeatured} featured, ` +
      `${checkedPublished - checkedFeatured} public; 0 drift, 0 hygiene issues, 0 broken links)`,
  )
}

runCheck()
