export const meta = {
  name: 'plan-investigate',
  description: 'Answer the investigation lenses of a plan: one plan-investigator per lens, each writing one note',
  whenToUse: 'Launched by the plan-engine skill at its Investigate step with the slug and the lenses still missing a note as args; not for direct use',
  phases: [
    { title: 'Investigate', detail: 'one plan-investigator per lens; each writes docs/flows/<slug>/notes/<lens>.md' },
  ],
}

// Agents write their own notes, so this returns only an index. A lens prompt is
// built from `args` alone, so a same-args relaunch hits the journal up to the
// first failed agent, then reruns it and every agent started after it. A failed
// lens is reported rather than retried; the engine decides what runs again.
// Each entry carries `error`: the agent's thrown error, with status `error`,
// and null otherwise.
const SCRIPT_VERSION = '3'
const MAX_LENSES = 6
const LENS_ID = /^[a-z0-9][a-z0-9-]*$/

// An agent that wrote nothing returns `note` as an empty string.
const RETURN_SCHEMA = {
  type: 'object',
  properties: {
    id: { type: 'string' },
    verdict: { type: 'string', pattern: '^[^\\r\\n]+$' },
    note: { type: 'string' },
    escalate: { type: 'string' },
  },
  required: ['id', 'verdict', 'note'],
  additionalProperties: false,
}

/*
<!-- SHARED-BLOCK:workflow-base START -->
*/
const SLUG = /^[a-z0-9][a-z0-9-]{0,63}$/
const ESCALATION_CHARS = 2000
const errors = []
const fail = (msg) => { errors.push(msg); log(msg) }
const escalations = []
// RegExp.test coerces its argument, which would pass ['some-slug'] or 123.
const matches = (re, value) => typeof value === 'string' && re.test(value)
const oneLine = (value) => typeof value === 'string' && value.trim() !== '' && !/[\r\n]/.test(value)
// Cut by code point, so no surrogate pair splits.
const foldTo = (text, max) => {
  const chars = [...String(text).replace(/\s+/g, ' ').trim()]
  return chars.length > max ? [...chars.slice(0, max - 1), '…'].join('') : chars.join('')
}
const SUBJECT_CHARS = 60
// `id` alone when there is no subject.
const agentLabel = (id, subject) => {
  const text = typeof subject === 'string' ? foldTo(subject, SUBJECT_CHARS) : ''
  return text ? [id, text].join(' · ') : id
}
/*
<!-- SHARED-BLOCK:workflow-base END -->
*/
/*
<!-- SHARED-BLOCK:workflow-escalation START -->
*/
const ESCALATION_CUT = ' [cut]'
// `key` is the entry's field naming what the agent ran for, as `{ lens: id }`.
// `escalate` is one text or a list of them; blank ones are dropped.
const collectEscalation = (name, key, ret) => {
  const list = ret ? [ret.escalate].flat().filter(Boolean) : []
  for (const e of list) {
    const text = (typeof e === 'string' ? e : JSON.stringify(e)).trim()
    if (!text) continue
    log(`${name} escalated: ${text}`)
    const cut = text.length > ESCALATION_CHARS
    escalations.push({ ...key, text: cut ? text.slice(0, ESCALATION_CHARS - ESCALATION_CUT.length) + ESCALATION_CUT : text })
  }
}
/*
<!-- SHARED-BLOCK:workflow-escalation END -->
*/

const a = args || {}
const index = (notes) => ({ slug: a.slug || null, notes, errors, script_version: SCRIPT_VERSION, escalations })

const argProblems = () => {
  const problems = []
  if (!matches(SLUG, a.slug)) problems.push(`slug ${JSON.stringify(a.slug)} does not match ${SLUG.source}`)
  if (!Array.isArray(a.lenses) || !a.lenses.length) {
    problems.push('lenses must be a non-empty array')
    return problems
  }
  if (a.lenses.length > MAX_LENSES) problems.push(`${a.lenses.length} lenses exceeds the limit of ${MAX_LENSES}`)
  const seen = new Set()
  a.lenses.forEach((lens, i) => {
    const id = lens && lens.id
    if (!matches(LENS_ID, id)) problems.push(`lens ${i}: id ${JSON.stringify(id)} does not match ${LENS_ID.source}`)
    else if (seen.has(id)) problems.push(`lens ${i}: id ${id} repeats, and two agents would share one note`)
    seen.add(id)
    const question = lens && lens.question
    if (!oneLine(question)) {
      problems.push(`lens ${i}: question must be one non-empty line, because a later line could pose as a \`note:\` line`)
    }
  })
  return problems
}

const problems = argProblems()
if (problems.length) {
  problems.forEach(fail)
  fail('no agent launched')
  return index([])
}

const notePath = (id) => `docs/flows/${a.slug}/notes/${id}.md`

const lensPrompt = (lens) => `lens: ${lens.id}
question: ${lens.question}
note: ${notePath(lens.id)}

Answer the question and write your note at that path, as your procedure says. If a file is already at that path, write nothing, return \`note\` as an empty string and say so in \`verdict\`. Return only \`{id, verdict, note}\`.`

/*
<!-- SHARED-BLOCK:workflow-names-note START -->
*/
// `note` is compared by suffix because an agent may report the path it resolved.
const noteFault = (note, expected) => {
  if (typeof note !== 'string' || !note.trim()) return 'no-note'
  const path = note.trim().replace(/\\/g, '/')
  return path === expected || path.endsWith(`/${expected}`) ? null : 'mismatch'
}
/*
<!-- SHARED-BLOCK:workflow-names-note END -->
*/

const toEntry = (lens, ret) => {
  const expected = notePath(lens.id)
  if (ret && ret.thrown !== undefined) {
    fail(`lens ${lens.id}: agent failed: ${ret.thrown}; check notes/ for what it wrote`)
    return { id: lens.id, status: 'error', verdict: null, note: null, error: ret.thrown }
  }
  if (!ret) {
    fail(`lens ${lens.id}: agent returned nothing; check notes/ for what it wrote`)
    return { id: lens.id, status: 'no-return', verdict: null, note: null, error: null }
  }
  const fault = noteFault(ret.note, expected)
  if (fault === 'no-note') {
    fail(`lens ${lens.id}: agent wrote no note: ${ret.verdict}`)
    return { id: lens.id, status: 'no-note', verdict: ret.verdict, note: null, error: null }
  }
  if (ret.id !== lens.id || fault) {
    fail(`lens ${lens.id}: agent returned id ${ret.id} and note ${ret.note}; expected ${expected}`)
    return { id: lens.id, status: 'mismatch', verdict: ret.verdict, note: ret.note, error: null }
  }
  return { id: lens.id, status: 'ok', verdict: ret.verdict, note: expected, error: null }
}

/*
<!-- SHARED-BLOCK:workflow-caught START -->
*/
// The schema forbids extra keys, so a real return never carries `thrown`.
const caught = async (run) => {
  try {
    return await run()
  } catch (e) {
    return { thrown: String((e && e.message) || e) }
  }
}
/*
<!-- SHARED-BLOCK:workflow-caught END -->
*/

phase('plan investigate')
phase('Investigate')
// Each thunk catches its own throw so the entry can name it; an uncaught one would resolve to null.
const returns = await parallel(a.lenses.map((lens) => () => caught(() => agent(lensPrompt(lens), {
  agentType: 'plan-investigator',
  schema: RETURN_SCHEMA,
  label: agentLabel(`lens ${lens.id}`, lens.question),
  phase: 'Investigate',
}))))

a.lenses.forEach((lens, i) => collectEscalation(`lens ${lens.id}`, { lens: lens.id }, returns[i]))

return index(a.lenses.map((lens, i) => toEntry(lens, returns[i])))
