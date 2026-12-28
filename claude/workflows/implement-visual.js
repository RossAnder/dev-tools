export const meta = {
  name: 'implement-visual',
  description: 'Judge the captured UI states of one milestone: ui-inspector agents over groups of at most four states, each writing one note',
  whenToUse: 'Launched by the implement-engine skill after a UI milestone\'s gate passes, with the slug, the milestone, the visual round, the capture directory, the chosen design, the states, controls and looks, and optionally each state\'s description as args; not for direct use',
  phases: [
    { title: 'Inspect', detail: 'one ui-inspector per group of at most four states; each writes docs/flows/<slug>/notes/run/visual-<milestone>-<round>-<n>.md' },
  ],
}

// Inspectors write their own notes, so this returns only an index: one entry
// per asked state, clean states first and then controls, each in args order.
// Controls are spread one per group before the clean states fill the groups,
// so as many inspectors as possible face a planted defect. A state's `status`
// is `ok` when its inspector returned a verdict for it, `no-return` when the
// inspector returned nothing, `error` when it threw or returned a malformed
// object, and `missing` when its return left the state out; `verdict` is null
// unless `ok`. Nothing is retried; the engine decides what runs again.
// A state carries its first DEFECTS_PER_STATE defects, with `defects_cut`
// counting the rest, and each defect's location and detail are cut to fixed
// lengths ending in CUT_MARK; the full list stays in the inspector's note. That
// keeps a twelve-state index's states under the 8,000-character result limit, as
// the twelve-state test in tests/visual.test.mjs checks; `escalations` come
// last, each capped at ESCALATION_CHARS, so a result they push over the limit
// loses those texts first and the engine reads the output file.
const SCRIPT_VERSION = '3'
const GROUP_SIZE = 4
const DEFECTS_PER_STATE = 1
const LOCATION_CHARS = 80
const DETAIL_CHARS = 160
const CUT_MARK = ' [cut; see note]'
const VERDICTS = ['pass', 'fail', 'unsure']
/*
<!-- SHARED-BLOCK:workflow-milestone-id START -->
*/
const MILESTONE_ID = /^[A-Za-z0-9][A-Za-z0-9-]*$/
/*
<!-- SHARED-BLOCK:workflow-milestone-id END -->
*/

const DEFECT_SCHEMA = {
  type: 'object',
  properties: {
    class: { type: 'string' },
    location: { type: 'string' },
    detail: { type: 'string' },
  },
  required: ['class', 'location', 'detail'],
  additionalProperties: false,
}

const RETURN_SCHEMA = {
  type: 'object',
  properties: {
    states: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          state: { type: 'string' },
          verdict: { type: 'string', enum: VERDICTS },
          defects: { type: 'array', items: DEFECT_SCHEMA },
          note: { type: 'string' },
        },
        required: ['state', 'verdict', 'defects', 'note'],
        additionalProperties: false,
      },
    },
    escalate: { type: 'string' },
  },
  required: ['states'],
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
const index = (states) => ({ states, errors, script_version: SCRIPT_VERSION, escalations })

const cap = (text, max) => (text.length > max ? text.slice(0, max - CUT_MARK.length) + CUT_MARK : text)
// A defect the schema let through malformed is passed on as it came.
const capDefect = (d) => (isObject(d) && typeof d.location === 'string' && typeof d.detail === 'string'
  ? { ...d, location: cap(d.location, LOCATION_CHARS), detail: cap(d.detail, DETAIL_CHARS) }
  : d)

const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v)

const nameListProblems = (key, list, { nonEmpty }) => {
  if (!Array.isArray(list)) return [`${key} must be an array of state names`]
  if (nonEmpty && !list.length) return [`${key} must be a non-empty array of state names`]
  return list
    .filter((s) => !matches(SLUG, s))
    .map((s) => `${key}: ${JSON.stringify(s)} does not match ${SLUG.source}`)
}

// `describe` is optional, but when given it describes every asked state and
// control and nothing else, so no state stands out by having or lacking one.
const describeProblems = (asked) => {
  if (a.describe === undefined) return []
  if (!isObject(a.describe)) return ['describe must be an object mapping each state and control to one line']
  const problems = []
  const keys = Object.keys(a.describe)
  keys.filter((k) => !asked.has(k))
    .forEach((k) => problems.push(`describe names ${JSON.stringify(k)}, which is in neither states nor controls`))
  ;[...asked].filter((s) => !Object.prototype.hasOwnProperty.call(a.describe, s))
    .forEach((s) => problems.push(`describe has no entry for ${s}; it must describe every state and control or be left out`))
  keys.filter((k) => asked.has(k) && !oneLine(a.describe[k]))
    .forEach((k) => problems.push(`describe.${k} must be a one-line string`))
  return problems
}

const argProblems = () => {
  const problems = []
  if (!matches(SLUG, a.slug)) problems.push(`slug ${JSON.stringify(a.slug)} does not match ${SLUG.source}`)
  if (!matches(MILESTONE_ID, a.milestone)) problems.push(`milestone ${JSON.stringify(a.milestone)} does not match ${MILESTONE_ID.source}`)
  if (!Number.isInteger(a.round) || a.round < 1) problems.push(`round ${JSON.stringify(a.round)} is not a positive integer`)
  if (!oneLine(a.capture_dir)) problems.push(`capture_dir ${JSON.stringify(a.capture_dir)} must be a one-line path`)
  if (!oneLine(a.design)) problems.push(`design ${JSON.stringify(a.design)} must be a one-line path`)
  const stateProblems = nameListProblems('states', a.states, { nonEmpty: true })
  const controlProblems = nameListProblems('controls', a.controls, { nonEmpty: false })
  problems.push(...stateProblems, ...controlProblems)
  if (stateProblems.length || controlProblems.length) {
    if (!Array.isArray(a.looks)) problems.push('looks must be an array')
    return problems
  }
  const seen = new Set()
  ;[...a.states, ...a.controls].forEach((s) => {
    if (seen.has(s)) problems.push(`state ${s} is named twice across states and controls`)
    seen.add(s)
  })
  problems.push(...describeProblems(seen))
  if (!Array.isArray(a.looks)) {
    problems.push('looks must be an array')
    return problems
  }
  a.looks.forEach((l, i) => {
    if (!isObject(l)) { problems.push(`looks[${i}] is not an object`); return }
    const taskOk = (Number.isInteger(l.task) && l.task >= 1) || oneLine(l.task)
    if (!taskOk) problems.push(`looks[${i}].task ${JSON.stringify(l.task)} is neither a positive integer nor a one-line ref`)
    if (!Number.isInteger(l.accept) || l.accept < 0) problems.push(`looks[${i}].accept ${JSON.stringify(l.accept)} is not a non-negative integer`)
    if (typeof l.behaviour !== 'string' || !l.behaviour.trim()) problems.push(`looks[${i}].behaviour must be a non-empty string`)
    if (!Array.isArray(l.states) || !l.states.length) {
      problems.push(`looks[${i}].states must be a non-empty array of state names`)
    } else {
      l.states.forEach((s) => {
        if (!seen.has(s)) problems.push(`looks[${i}].states names ${JSON.stringify(s)}, which is in neither states nor controls`)
      })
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

const units = [
  ...a.states.map((state) => ({ state, control: false })),
  ...a.controls.map((state) => ({ state, control: true })),
]

const groupCount = Math.ceil(units.length / GROUP_SIZE)
const groups = Array.from({ length: groupCount }, () => [])
a.controls.forEach((state, i) => groups[i % groupCount].push({ state, control: true }))
let next = 0
a.states.forEach((state) => {
  while (groups[next].length >= GROUP_SIZE) next += 1
  groups[next].push({ state, control: false })
})

const notePath = (n) => `docs/flows/${a.slug}/notes/run/visual-${a.milestone}-${a.round}-${n}.md`

// A prompt must not show which states are controls: no flag, states in name
// order, and a control carrying the looks of the clean states on its surface
// (the name up to its last '-'), or every look when none shares that surface.
// A look's number is its 1-based position in `a.looks`, the same in every prompt.
const surfaceOf = (name) => {
  const cut = name.lastIndexOf('-')
  return cut < 0 ? name : name.slice(0, cut)
}
const numbered = a.looks.map((look, i) => ({ k: i + 1, look }))
const looksOf = (u) => {
  if (!u.control) return numbered.filter(({ look }) => look.states.includes(u.state)).map(({ k }) => k)
  const surface = surfaceOf(u.state)
  const sameSurface = (s) => a.states.includes(s) && surfaceOf(s) === surface
  if (!a.states.some(sameSurface)) return numbered.map(({ k }) => k)
  return numbered.filter(({ look }) => look.states.some(sameSurface)).map(({ k }) => k)
}
const byName = (x, y) => (x.state < y.state ? -1 : x.state > y.state ? 1 : 0)

// A control's description follows its looks exactly as a clean state's does.
const described = (state) => (a.describe === undefined ? '' : `; shows: ${a.describe[state]}`)

const inspectorPrompt = (group, n) => {
  const lines = [...group].sort(byName).map((u) => ({ state: u.state, ks: looksOf(u) }))
  const carried = new Set(lines.flatMap(({ ks }) => ks))
  const looks = numbered.filter(({ k }) => carried.has(k))
  return `slug: ${a.slug}
milestone: ${a.milestone}
round: ${a.round}
capture_dir: ${a.capture_dir}
design: ${a.design}
note: ${notePath(n)}
states:
${lines.map(({ state, ks }) => `- ${state}: looks ${ks.length ? ks.join(', ') : 'none'}${described(state)}`).join('\n')}
looks:
${looks.length ? looks.map(({ k, look }) => `- ${k}: ${JSON.stringify({ task: look.task, accept: look.accept, behaviour: look.behaviour })}`).join('\n') : '- none'}

Judge these states as your procedure says, write your note at that path, and return only \`{states}\`, one entry per state above in its order.`
}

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

const entry = (u, status, fields) => ({
  state: u.state,
  control: u.control,
  status,
  verdict: null,
  defects: [],
  defects_cut: 0,
  note: null,
  error: null,
  ...fields,
})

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

const toEntries = (group, n, ret) => {
  const expected = notePath(n)
  const label = `group ${n} (${group.map((u) => u.state).join(', ')})`
  if (ret && ret.thrown !== undefined) {
    fail(`${label}: inspector failed: ${ret.thrown}`)
    return group.map((u) => entry(u, 'error', { error: ret.thrown }))
  }
  if (!ret) {
    fail(`${label}: inspector returned nothing`)
    return group.map((u) => entry(u, 'no-return', {}))
  }
  collectEscalation(label, { note: expected }, ret)
  if (!Array.isArray(ret.states)) {
    const error = 'returned no states array'
    fail(`${label}: inspector ${error}`)
    return group.map((u) => entry(u, 'error', { error }))
  }
  const asked = new Set(group.map((u) => u.state))
  const byState = new Map()
  ret.states.forEach((s) => {
    const name = s && s.state
    if (!asked.has(name)) fail(`${label}: inspector returned state ${JSON.stringify(name)}, which it was not asked`)
    else if (byState.has(name)) fail(`${label}: inspector returned state ${name} twice; the first kept`)
    else byState.set(name, s)
  })
  return group.map((u) => {
    const s = byState.get(u.state)
    if (!s) {
      const error = 'inspector returned no entry for this state'
      fail(`state ${u.state}: ${error}`)
      return entry(u, 'missing', { error })
    }
    if (!VERDICTS.includes(s.verdict) || !Array.isArray(s.defects)) {
      const error = `returned verdict ${JSON.stringify(s.verdict)} or defects not an array`
      fail(`state ${u.state}: inspector ${error}`)
      return entry(u, 'error', { error })
    }
    const fields = {
      verdict: s.verdict,
      defects: s.defects.slice(0, DEFECTS_PER_STATE).map(capDefect),
      defects_cut: Math.max(0, s.defects.length - DEFECTS_PER_STATE),
    }
    const fault = noteFault(s.note, expected)
    if (fault === 'no-note') {
      const error = 'wrote no note'
      fail(`state ${u.state}: inspector ${error}`)
      return entry(u, 'ok', { ...fields, error })
    }
    if (fault) {
      const error = `returned note ${s.note}; expected ${expected}`
      fail(`state ${u.state}: inspector ${error}`)
      return entry(u, 'ok', { ...fields, note: s.note, error })
    }
    return entry(u, 'ok', { ...fields, note: expected })
  })
}

phase(`implement visual ${a.milestone}`)
phase('Inspect')
const returns = await Promise.all(groups.map((group, i) => caught(() => agent(inspectorPrompt(group, i + 1), {
  agentType: 'ui-inspector',
  schema: RETURN_SCHEMA,
  label: agentLabel(`inspect ${i + 1}`, [...group].sort(byName).map((u) => u.state).join(', ')),
  phase: 'Inspect',
}))))

const results = new Map()
groups.forEach((group, i) => toEntries(group, i + 1, returns[i]).forEach((e) => results.set(e.state, e)))

return index(units.map((u) => results.get(u.state)))
