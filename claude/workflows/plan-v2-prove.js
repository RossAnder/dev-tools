export const meta = {
  name: 'plan-v2-prove',
  description: 'Cold-read the milestones of a v2 plan: one plan-cold-reader per milestone, each writing one note',
  whenToUse: 'Launched by the plan-v2-engine skill at its Prove step with the slug and the milestones to cold-read as args; not for direct use',
  phases: [
    { title: 'Cold read', detail: 'one plan-cold-reader per milestone; each writes docs/flows/<slug>/notes/cold-read-<milestone>.md' },
  ],
}

// Agents write their own notes, so this returns only an index. A milestone
// prompt is built from `args` alone, so a same-args relaunch hits the journal up
// to the first failed agent, then reruns it and every agent started after it. A
// failed read is reported rather than retried; the engine decides what runs again.
// Each entry carries `error`: the agent's thrown error, with status `error`,
// and null otherwise.
const SCRIPT_VERSION = '2'
const SLUG = /^[a-z0-9][a-z0-9-]{0,63}$/
const MILESTONE_ID = /^[A-Za-z0-9][A-Za-z0-9-]*$/
const ESCALATION_CHARS = 2000

// An agent that wrote nothing returns `note` as an empty string.
const RETURN_SCHEMA = {
  type: 'object',
  properties: {
    unactionable: { type: 'integer', minimum: 0 },
    false_premises: { type: 'integer', minimum: 0 },
    note: { type: 'string' },
    escalate: { type: 'string' },
  },
  required: ['unactionable', 'false_premises', 'note'],
  additionalProperties: false,
}

const errors = []
const fail = (msg) => { errors.push(msg); log(msg) }
const escalations = []

const a = args || {}
const index = (reads) => ({ slug: a.slug || null, reads, errors, script_version: SCRIPT_VERSION, escalations })

// RegExp.test coerces its argument, which would pass ['some-slug'] or 123.
const matches = (re, value) => typeof value === 'string' && re.test(value)

const argProblems = () => {
  const problems = []
  if (!matches(SLUG, a.slug)) problems.push(`slug ${JSON.stringify(a.slug)} does not match ${SLUG.source}`)
  if (!Array.isArray(a.milestones) || !a.milestones.length) {
    problems.push('milestones must be a non-empty array')
    return problems
  }
  // Ids are compared case-folded because notes on a case-insensitive filesystem would collide.
  const seenIds = new Set()
  const seenTasks = new Map()
  a.milestones.forEach((m, i) => {
    const id = m && m.id
    if (!matches(MILESTONE_ID, id)) problems.push(`milestone ${i}: id ${JSON.stringify(id)} does not match ${MILESTONE_ID.source}`)
    else if (seenIds.has(id.toLowerCase())) problems.push(`milestone ${i}: id ${id} repeats, and two agents would share one note`)
    else seenIds.add(id.toLowerCase())
    const tasks = m && m.tasks
    if (!Array.isArray(tasks) || !tasks.length) {
      problems.push(`milestone ${i}: tasks must be a non-empty array`)
      return
    }
    tasks.forEach((n) => {
      if (!Number.isInteger(n) || n < 1) problems.push(`milestone ${i}: task ${JSON.stringify(n)} is not a positive integer`)
      else if (seenTasks.has(n)) problems.push(`milestone ${i}: task ${n} is already in milestone ${seenTasks.get(n)}`)
      else seenTasks.set(n, i)
    })
  })
  return problems
}

const problems = argProblems()
if (problems.length) {
  problems.forEach(fail)
  fail('no agent launched')
  return index([])
}

const notePath = (id) => `docs/flows/${a.slug}/notes/cold-read-${id}.md`

const fetchLines = (n) => `- task ${n}: \`tomlctl plan view --slug ${a.slug} --for worker --task ${n}\`, then \`tomlctl tasks show ${n} --slug ${a.slug} --select id,files\``

const milestonePrompt = (m) => `milestone: ${m.id}, tasks ${m.tasks.join(', ')}
note: ${notePath(m.id)}

Fetch each task with these commands, run as given:
${m.tasks.map(fetchLines).join('\n')}

Read the milestone as a worker and write your note at that path, as your procedure says. If a file is already at that path, write nothing and return \`note\` as an empty string. Return only \`{unactionable, false_premises, note}\`.`

// `note` is compared by suffix because an agent may report the path it resolved.
const namesNote = (returned, expected) => {
  const path = returned.replace(/\\/g, '/')
  return path === expected || path.endsWith(`/${expected}`)
}

const toEntry = (m, ret) => {
  const expected = notePath(m.id)
  if (ret && ret.thrown !== undefined) {
    fail(`milestone ${m.id}: agent failed: ${ret.thrown}; check notes/ for what it wrote`)
    return { id: m.id, status: 'error', unactionable: null, false_premises: null, note: null, error: ret.thrown }
  }
  if (!ret) {
    fail(`milestone ${m.id}: agent returned nothing; check notes/ for what it wrote`)
    return { id: m.id, status: 'no-return', unactionable: null, false_premises: null, note: null, error: null }
  }
  const counts = { unactionable: ret.unactionable, false_premises: ret.false_premises }
  if (!ret.note) {
    fail(`milestone ${m.id}: agent wrote no note`)
    return { id: m.id, status: 'no-note', ...counts, note: null, error: null }
  }
  if (!namesNote(ret.note, expected)) {
    fail(`milestone ${m.id}: agent returned note ${ret.note}; expected ${expected}`)
    return { id: m.id, status: 'mismatch', ...counts, note: ret.note, error: null }
  }
  return { id: m.id, status: 'ok', ...counts, note: expected, error: null }
}

// The schema forbids extra keys, so a real return never carries `thrown`.
const caught = async (run) => {
  try {
    return await run()
  } catch (e) {
    return { thrown: String((e && e.message) || e) }
  }
}

phase('Cold read')
// Each thunk catches its own throw so the entry can name it; an uncaught one would resolve to null.
const returns = await parallel(a.milestones.map((m) => () => caught(() => agent(milestonePrompt(m), {
  agentType: 'plan-cold-reader',
  schema: RETURN_SCHEMA,
  label: `milestone ${m.id}`,
  phase: 'Cold read',
}))))

a.milestones.forEach((m, i) => {
  const raw = returns[i] && returns[i].escalate
  if (typeof raw !== 'string' || !raw.trim()) return
  const text = raw.trim()
  log(`milestone ${m.id} escalated: ${text}`)
  escalations.push({ milestone: m.id, text: text.length > ESCALATION_CHARS ? text.slice(0, ESCALATION_CHARS) : text })
})

return index(a.milestones.map((m, i) => toEntry(m, returns[i])))
