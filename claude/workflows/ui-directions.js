export const meta = {
  name: 'ui-directions',
  description: 'Build two or three directions of each UI surface of a milestone in the real app, each in its own tree outside the repository, then have a blind critic compare them with today\'s screen',
  whenToUse: 'Launched by the plan-engine skill before the user\'s first look, with the slug, the milestone, the repository root and the surfaces, each with its directions and their trees, as args; not for direct use',
  phases: [
    { title: 'Build', detail: 'one direction-builder per direction, at most three at once; each leaves its captures, changes.patch and notes.md under round-directions/<name>/' },
    { title: 'Critique', detail: 'plan critique open per surface, one ui-critic per reading, then plan critique read; a reading that cannot be read is asked for once more' },
  ],
}

// The trees, the draft surface records and today's capture are all made before the
// launch, and the trees are removed after it. This script asks nobody and picks
// nothing: it ends before the user looks. A script has no shell, so a
// `verification` agent runs the two critique verbs, and what it hands back is
// parsed here and never trusted as a prompt.
// It returns paths, not verdicts. A direction's `status` is what its builder said:
// `ok`, `failed`, `no-return` or `error`. `judged` is whether the critique holds it,
// which goes by the folder on disk, and is null when there is no critique. A
// surface's `status` is `read`; `partial`, when `unread` names readings that stayed
// unreadable; `unread`, when all did; `not-built`, when no direction came through;
// or `not-opened` and `not-read`, when that verb failed.
// `escalations` sits last so a cut result loses those texts first.
const SCRIPT_VERSION = '2'
const MAX_BUILDERS = 3
const MIN_DIRECTIONS = 2
const MAX_DIRECTIONS = 3
// Two readings that compare, and one of the states today's screen never had.
const MAX_READINGS = 3
const COMMAND_TIMEOUT = 120
const REASON_CHARS = 300
// The names `plan critique` keeps for itself among the folders of the round.
const TAKEN_NAME = /^(today|reading(-.*)?)$/
/*
<!-- SHARED-BLOCK:workflow-milestone-id START -->
*/
const MILESTONE_ID = /^[A-Za-z0-9][A-Za-z0-9-]*$/
/*
<!-- SHARED-BLOCK:workflow-milestone-id END -->
*/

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
const collect = (from, ret) => collectEscalation(from, { from }, ret)

const a = args || {}
const index = (surfaces) => ({ surfaces, errors, script_version: SCRIPT_VERSION, escalations })
const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v)

// Paths are compared as text, since a script cannot ask the disk. Both separators,
// both spellings of a Windows drive and every letter case are folded together: that
// can refuse a tree that is fine, and never lets through one inside the repository.
const ABSOLUTE = /^([\\/]|[A-Za-z]:[\\/])/
const folded = (path) => path
  .replace(/\\/g, '/')
  .replace(/\/{2,}/g, '/')
  .replace(/^\/([A-Za-z])(?=\/|$)/, '$1:')
  .replace(/\/$/, '')
  .toLowerCase()
const isWithin = (inner, outer) => inner === outer || inner.startsWith(`${outer}/`)
const pathProblem = (path) => {
  if (!oneLine(path) || !ABSOLUTE.test(path)) return 'is not a one-line absolute path'
  if (path.split(/[\\/]/).some((part) => part === '.' || part === '..')) return 'holds a `.` or `..` segment'
  return null
}

const argProblems = () => {
  const problems = []
  if (!matches(SLUG, a.slug)) problems.push(`slug ${JSON.stringify(a.slug)} does not match ${SLUG.source}`)
  if (!matches(MILESTONE_ID, a.milestone)) problems.push(`milestone ${JSON.stringify(a.milestone)} does not match ${MILESTONE_ID.source}`)
  const rootProblem = pathProblem(a.root)
  if (rootProblem) problems.push(`root ${JSON.stringify(a.root)} ${rootProblem}`)
  if (!Array.isArray(a.surfaces) || !a.surfaces.length) {
    problems.push('surfaces must be a non-empty array')
    return problems
  }
  const ids = new Set()
  const trees = []
  a.surfaces.forEach((s, i) => {
    if (!isObject(s) || !matches(SLUG, s.id)) {
      problems.push(`surfaces[${i}].id does not match ${SLUG.source}`)
      return
    }
    if (ids.has(s.id)) problems.push(`surface ${s.id} is given twice`)
    ids.add(s.id)
    const count = Array.isArray(s.directions) ? s.directions.length : 0
    if (count < MIN_DIRECTIONS || count > MAX_DIRECTIONS) {
      problems.push(`surface ${s.id} must have ${MIN_DIRECTIONS} or ${MAX_DIRECTIONS} directions`)
      return
    }
    const names = new Set()
    s.directions.forEach((d, k) => {
      const at = `surface ${s.id}, directions[${k}]`
      if (!isObject(d)) { problems.push(`${at} is not an object`); return }
      if (!matches(SLUG, d.name)) problems.push(`${at}: name ${JSON.stringify(d.name)} does not match ${SLUG.source}`)
      else if (TAKEN_NAME.test(d.name)) problems.push(`${at}: name ${d.name} is taken by the round's own folders`)
      else if (names.has(d.name)) problems.push(`${at}: name ${d.name} is given twice`)
      names.add(d.name)
      if (!oneLine(d.idea)) problems.push(`${at}: idea must be one line saying what the page is built around`)
      const treeProblem = pathProblem(d.tree)
      if (treeProblem) { problems.push(`${at}: tree ${JSON.stringify(d.tree)} ${treeProblem}`); return }
      const tree = folded(d.tree)
      if (!rootProblem) {
        const root = folded(a.root)
        if (isWithin(tree, root)) problems.push(`${at}: tree ${d.tree} is the repository or lies under it`)
        else if (isWithin(root, tree)) problems.push(`${at}: tree ${d.tree} holds the repository`)
      }
      if (trees.some((other) => isWithin(tree, other) || isWithin(other, tree))) {
        problems.push(`${at}: tree ${d.tree} is, holds or lies under another direction's tree`)
      }
      trees.push(tree)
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

const root = a.root.replace(/[\\/]+$/, '')
const roundDir = (surface) => `.implement-runs/${a.slug}/ui/${a.milestone}/${surface}/round-directions`
const folderOf = (surface, name) => `${roundDir(surface)}/${name}`
const notePath = (surface, reading) => `docs/flows/${a.slug}/notes/run/ui-${a.milestone}-${surface}-directions-${reading}.md`
const flagsOf = (surface, reading) => `--slug ${a.slug} --milestone ${a.milestone} --surface ${surface} --round directions --reading ${reading}`

const STR = { type: 'string' }
const BUILD_SCHEMA = {
  type: 'object',
  properties: {
    status: { type: 'string', enum: ['done', 'failed'] },
    reason: STR,
    escalate: STR,
  },
  required: ['status', 'reason'],
  additionalProperties: false,
}
/*
<!-- SHARED-BLOCK:workflow-critic START -->
*/
const CRITIC_SCHEMA = {
  type: 'object',
  properties: { note: { type: 'string' }, escalate: { type: 'string' } },
  required: ['note'],
  additionalProperties: false,
}
// Follows the line of flags. It names no pair, surface or test, so the critic is
// tried under the words a real comparison uses.
const CRITIC_ASK = 'Judge this one reading as your procedure says. The line above is the whole of your flags. Write your note, and only then return its path as `note`.'
/*
<!-- SHARED-BLOCK:workflow-critic END -->
*/
const RUNS_SCHEMA = {
  type: 'object',
  properties: {
    runs: {
      type: 'array',
      items: {
        type: 'object',
        properties: { surface: STR, outcome: { type: 'string', enum: ['pass', 'fail', 'timeout', 'flaky'] }, output: STR },
        required: ['surface', 'outcome', 'output'],
        additionalProperties: false,
      },
    },
    escalate: STR,
  },
  required: ['runs'],
  additionalProperties: false,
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

const builderPrompt = (surface, d) => `slug: ${a.slug}
milestone: ${a.milestone}
surface: ${surface.id}
direction: ${d.name}
idea: ${d.idea}
other directions: ${surface.directions.filter((o) => o !== d).map((o) => o.idea).join(' | ')}
tree: ${d.tree}
root: ${root}
folder: ${root}/${folderOf(surface.id, d.name)}

Build this one direction as your procedure says, inside the tree. Return \`status\` \`done\` once your folder holds the patch, the notes and the captures of every state, and otherwise \`failed\`, with the reason in one line.`

const build = async (surface, d) => {
  const label = `${surface.id}/${d.name}`
  const ret = await caught(() => agent(builderPrompt(surface, d), {
    agentType: 'direction-builder',
    schema: BUILD_SCHEMA,
    label: agentLabel(`build ${label}`, d.idea),
    phase: 'Build',
  }))
  collect(`direction ${label}`, ret)
  const folder = folderOf(surface.id, d.name)
  const entry = (status, error) => {
    if (error) fail(`direction ${label}: ${error}`)
    return { name: d.name, status, judged: null, folder, patch: `${folder}/changes.patch`, notes: `${folder}/notes.md`, error }
  }
  if (!ret) return entry('no-return', 'its builder returned nothing')
  if (ret.thrown !== undefined) return entry('error', `its builder failed: ${foldTo(ret.thrown, REASON_CHARS)}`)
  if (ret.status === 'done') return entry('ok', null)
  if (ret.status === 'failed') return entry('failed', `not built: ${foldTo(ret.reason || 'no reason given', REASON_CHARS)}`)
  return entry('error', `its builder returned status ${JSON.stringify(ret.status)}`)
}

// One `verification` agent runs `commandOf(surface)` for each surface. Returns a
// map from surface id to `{ output }` or `{ error }`.
const runPerSurface = async (verb, surfaces, commandOf) => {
  const prompt = [
    'commands:',
    ...surfaces.flatMap((s) => [`- ${commandOf(s.id)}`, `  timeout: ${COMMAND_TIMEOUT}`]),
    'keep_going: true',
    '',
    'Run the commands as your procedure says, from the repository root. Return one entry per command under `runs`, as `{surface, outcome, output}`: `surface` is the name below for that command, and `output` is every line `tomlctl gate extract` printed after `--- tail ---` for it, byte for byte, whatever the outcome.',
    'surfaces:',
    ...surfaces.map((s) => `  ${s.id}: ${commandOf(s.id)}`),
  ].join('\n')
  const ret = await caught(() => agent(prompt, {
    agentType: 'verification',
    schema: RUNS_SCHEMA,
    label: agentLabel(`critique ${verb}`, surfaces.map((s) => s.id).join(', ')),
    phase: 'Critique',
  }))
  collect(`critique ${verb}`, ret)
  const runs = ret && Array.isArray(ret.runs) ? ret.runs.filter(isObject) : []
  const without = !ret ? 'the verification agent returned nothing'
    : ret.thrown !== undefined ? `the verification agent failed: ${foldTo(ret.thrown, REASON_CHARS)}`
      : 'the verification agent returned no result for it'
  return new Map(surfaces.map((s) => {
    const run = runs.find((r) => r.surface === s.id)
    if (!run || typeof run.output !== 'string') return [s.id, { error: without }]
    if (run.outcome !== 'pass' && run.outcome !== 'flaky') return [s.id, { error: `${run.outcome}: ${foldTo(run.output, REASON_CHARS)}` }]
    return [s.id, { output: run.output }]
  }))
}

const openCommand = (id) => `tomlctl plan critique open --slug ${a.slug} --milestone ${a.milestone} --surface ${id} --round directions --get args`
const readCommand = (id) => `tomlctl plan critique read --slug ${a.slug} --milestone ${a.milestone} --surface ${id} --round directions --select 'next,unread.*.reading,candidates.*.name'`
const readPartialCommand = (id) => `tomlctl plan critique read --slug ${a.slug} --milestone ${a.milestone} --surface ${id} --round directions --partial --select 'next,unread.*.reading,candidates.*.name'`

// The readings `open` laid out. Only their numbers are taken from its output.
const readingsIn = (id, output) => {
  const lines = output.split(/\r?\n/).map((line) => line.trim())
  return Array.from({ length: MAX_READINGS }, (_, i) => i + 1).filter((k) => lines.includes(flagsOf(id, k)))
}

// What `read` printed: `unread` the readings it could not read, `candidates` the
// names it judged, null when it saved no critique.
const verdictIn = (output, readings) => {
  for (const line of output.split(/\r?\n/).reverse()) {
    let said
    try { said = JSON.parse(line) } catch { continue }
    if (!isObject(said)) continue
    const unread = said['unread.*.reading']
    const candidates = said['candidates.*.name']
    if (said.next === 'reread') {
      return { unread: Array.isArray(unread) ? readings.filter((k) => unread.includes(k)) : readings, candidates: null }
    }
    if (Array.isArray(candidates)) {
      return { unread: Array.isArray(unread) ? readings.filter((k) => unread.includes(k)) : [], candidates }
    }
  }
  return null
}

const criticPrompt = (id, reading, isAgain) => `${flagsOf(id, reading)}

${CRITIC_ASK}${isAgain ? ' An earlier note on this reading could not be used.' : ''}`

// The critic's note is its result, and `plan critique read` is what says whether it
// can be used, so a return is only logged.
const critique = async (id, reading, isAgain) => {
  const label = `critic ${id} ${reading}${isAgain ? ' again' : ''}`
  const ret = await caught(() => agent(criticPrompt(id, reading, isAgain), {
    agentType: 'ui-critic',
    schema: CRITIC_SCHEMA,
    label,
    phase: 'Critique',
  }))
  collect(label, ret)
  if (!ret) log(`${label}: returned nothing`)
  else if (ret.thrown !== undefined) log(`${label}: failed: ${foldTo(ret.thrown, REASON_CHARS)}`)
}

phase(`ui directions ${a.milestone}`)
phase('Build')
const queue = a.surfaces.flatMap((surface) => surface.directions.map((d) => ({ surface, d })))
const built = new Map()
const builder = async () => {
  while (queue.length) {
    const { surface, d } = queue.shift()
    built.set(d, await build(surface, d))
  }
}
await Promise.all(Array.from({ length: MAX_BUILDERS }, builder))

const results = new Map(a.surfaces.map((s) => [s.id, {
  surface: s.id,
  status: 'not-built',
  critique: null,
  directions: s.directions.map((d) => built.get(d)),
  critic_notes: [],
  unread: [],
  error: null,
}]))
const settle = (id, status, error) => {
  Object.assign(results.get(id), { status, error })
  if (error) fail(`surface ${id}: ${error}`)
}

const standing = a.surfaces.filter((s) => {
  if (results.get(s.id).directions.some((d) => d.status === 'ok')) return true
  settle(s.id, 'not-built', 'no direction was built, so there is nothing to compare')
  return false
})

const readings = new Map()
// Records what `read` said of each surface, and returns those still to be read.
const takeVerdicts = (surfaces, runs) => surfaces.filter((s) => {
  const run = runs.get(s.id)
  const verdict = run.error ? null : verdictIn(run.output, readings.get(s.id))
  if (!verdict) {
    settle(s.id, 'not-read', `\`plan critique read\` gave no verdict: ${run.error || foldTo(run.output, REASON_CHARS)}`)
    return false
  }
  const result = results.get(s.id)
  result.unread = verdict.unread.map((reading) => ({ reading, note: notePath(s.id, reading) }))
  if (verdict.candidates) {
    result.status = verdict.unread.length ? 'partial' : 'read'
    result.critique = `${roundDir(s.id)}/critique.json`
    result.directions.forEach((d) => { d.judged = verdict.candidates.includes(d.name) })
    return false
  }
  result.status = 'unread'
  return true
})

if (standing.length) {
  phase('Critique')
  const opened = await runPerSurface('open', standing, openCommand)
  const laidOut = standing.filter((s) => {
    const run = opened.get(s.id)
    const found = run.error ? [] : readingsIn(s.id, run.output)
    if (!found.length) {
      settle(s.id, 'not-opened', `\`plan critique open\` laid out no reading: ${run.error || foldTo(run.output, REASON_CHARS)}`)
      return false
    }
    readings.set(s.id, found)
    results.get(s.id).critic_notes = found.map((k) => notePath(s.id, k))
    return true
  })

  if (laidOut.length) {
    await Promise.all(laidOut.flatMap((s) => readings.get(s.id).map((k) => critique(s.id, k, false))))
    const again = takeVerdicts(laidOut, await runPerSurface('read', laidOut, readCommand))
    if (again.length) {
      await Promise.all(again.flatMap((s) => results.get(s.id).unread.map((u) => critique(s.id, u.reading, true))))
      // With every note readable, `--partial` changes nothing, so one run settles both cases.
      takeVerdicts(again, await runPerSurface('read again', again, readPartialCommand))
    }
  }
}

for (const result of results.values()) {
  result.unread.forEach((u) => fail(`surface ${result.surface}: reading ${u.reading} stayed unread: ${u.note}`))
  result.directions.forEach((d) => {
    if (d.judged === false && d.status === 'ok') {
      d.error = 'its builder said it was done, but its folder held no capture to judge'
      fail(`direction ${result.surface}/${d.name}: ${d.error}`)
    }
    if (d.judged && d.status !== 'ok') fail(`direction ${result.surface}/${d.name}: was judged all the same, since its folder holds a capture`)
  })
}

return index([...results.values()])
