export const meta = {
  name: 'implement-milestone',
  description: 'Run the dispatchable tasks of one milestone through a rolling pool: one plan-worker per task, each writing its own status and one run note',
  whenToUse: 'Launched by the implement-engine skill with the slug, the milestone and its dispatchable tasks as args; not for direct use',
  phases: [
    { title: 'Run', detail: 'a rolling pool of plan-worker-lite and plan-worker-deep; each writes docs/flows/<slug>/notes/run/task-<n>.md' },
  ],
}

// A relaunch is always a fresh run, never a resume: workers write their own
// task status, so a journal hit would replay a return the store has since
// moved past. Workers write their own notes, so this returns only an index.
// The pool has no size of its own: whenever one returns, every task that can
// start does, in args order, being one whose `needs` and `after` ids all
// returned `done`, which no running task names in its `conflicts`, and which a
// full compile cap does not hold back. The optional `max_compile_parallel` caps the running
// tasks holding a crate source file (`.rs` or `Cargo.toml`), since their
// compile checks contend on one build lock. A task marked `builds` runs its own building
// check, so at most `max_build_parallel` (default 2) of those run at once; the
// build lock serialises their builds, and the cap bounds the wait on it.
// A task behind a non-`done` return is reported `blocked` and never dispatched. Nothing is
// retried; the engine's drain decides what runs again. `error` is a thrown
// error or a bad return, and null otherwise. A worker agent type the runtime
// cannot find fails every launch alike, so the first such throw stops new starts:
// the tasks in flight drain, the rest are reported `blocked`, and `errors` gets
// one line for it. The first return carrying `drain: true` stops new starts the
// same way: the tasks in flight finish, the rest are reported `held`, and the
// index gains `drained: true`. `escalations` sits last so a cut result loses those texts first.
const SCRIPT_VERSION = '12'
const DEFAULT_BUILD_PARALLEL = 2
const MAX_NEEDS_FILES = 16
const MISSING_AGENT = /agent type\b.*\bnot found/i
/*
<!-- SHARED-BLOCK:workflow-milestone-id START -->
*/
const MILESTONE_ID = /^[A-Za-z0-9][A-Za-z0-9-]*$/
/*
<!-- SHARED-BLOCK:workflow-milestone-id END -->
*/

const WORKERS = {
  lite: { agentType: 'plan-worker-lite' },
  deep: { agentType: 'plan-worker-deep' },
}

// `note` is an empty string when the worker wrote none; `handover` likewise.
// `needs_files` is optional: the files a `failed` task would also edit. An
// entry that breaks `needsFilesProblem` empties it and sets the entry's `error`.
// `escalate` is optional: one text for the orchestrator, outside the row's status.
const RETURN_SCHEMA = {
  type: 'object',
  properties: {
    task: { type: 'integer', minimum: 1 },
    status: { type: 'string', enum: ['done', 'failed', 'parked', 'error'] },
    note: { type: 'string' },
    files_touched: { type: 'array', items: { type: 'string' } },
    deviations: { type: 'array', items: { type: 'string' } },
    handover: { type: 'string' },
    needs_files: { type: 'array', items: { type: 'string' } },
    escalate: { type: 'string' },
    drain: { type: 'boolean' },
  },
  required: ['task', 'status', 'note', 'files_touched', 'deviations', 'handover'],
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
// Set by the first return carrying `drain: true`; once set, nothing new starts.
let drained = false

const a = args || {}
const index = (tasks) => ({
  slug: a.slug || null, milestone: a.milestone || null, tasks, errors, script_version: SCRIPT_VERSION,
  ...(drained ? { drained: true } : {}),
  escalations,
})

const isId = (n) => Number.isInteger(n) && n >= 1
const hasWorker = (executor) => typeof executor === 'string' && Object.prototype.hasOwnProperty.call(WORKERS, executor)

// The ids a task waits on: its `needs`, then its optional `after`.
const gates = (t) => [...t.needs, ...(t.after || [])]

// Kahn's algorithm over `needs` and `after`; whatever never reaches in-degree zero is on or behind a cycle.
const cycleMembers = (tasks) => {
  const indegree = new Map(tasks.map((t) => [t.id, new Set(gates(t)).size]))
  const dependents = new Map(tasks.map((t) => [t.id, []]))
  tasks.forEach((t) => new Set(gates(t)).forEach((n) => dependents.get(n).push(t.id)))
  const queue = tasks.filter((t) => indegree.get(t.id) === 0).map((t) => t.id)
  while (queue.length) {
    const id = queue.shift()
    dependents.get(id).forEach((d) => {
      indegree.set(d, indegree.get(d) - 1)
      if (indegree.get(d) === 0) queue.push(d)
    })
  }
  return tasks.filter((t) => indegree.get(t.id) > 0).map((t) => t.id)
}

const argProblems = () => {
  const problems = []
  if (!matches(SLUG, a.slug)) problems.push(`slug ${JSON.stringify(a.slug)} does not match ${SLUG.source}`)
  if (!matches(MILESTONE_ID, a.milestone)) problems.push(`milestone ${JSON.stringify(a.milestone)} does not match ${MILESTONE_ID.source}`)
  if (!oneLine(a.root)) problems.push(`root ${JSON.stringify(a.root)} must be a one-line path`)
  const compileCap = a.max_compile_parallel
  if (compileCap !== undefined && (!Number.isInteger(compileCap) || compileCap < 1)) {
    problems.push(`max_compile_parallel ${JSON.stringify(compileCap)} must be a positive integer when present`)
  }
  const buildCap = a.max_build_parallel
  if (buildCap !== undefined && (!Number.isInteger(buildCap) || buildCap < 1)) {
    problems.push(`max_build_parallel ${JSON.stringify(buildCap)} must be a positive integer when present`)
  }
  if (!Array.isArray(a.tasks) || !a.tasks.length) {
    problems.push('tasks must be a non-empty array')
    return problems
  }
  const ids = new Set()
  a.tasks.forEach((t, i) => {
    const id = t && t.id
    if (!isId(id)) problems.push(`task ${i}: id ${JSON.stringify(id)} is not a positive integer`)
    else if (ids.has(id)) problems.push(`task ${i}: id ${id} repeats, and two workers would share one row`)
    else ids.add(id)
  })
  let shaped = true
  const unmarked = []
  a.tasks.forEach((t, i) => {
    const name = isId(t && t.id) ? `task ${t.id}` : `task ${i}`
    if (!hasWorker(t && t.executor)) problems.push(`${name}: executor ${JSON.stringify(t && t.executor)} is neither lite nor deep`)
    const buildsFlag = t && t.builds
    if (buildsFlag !== undefined && typeof buildsFlag !== 'boolean') problems.push(`${name}: builds ${JSON.stringify(buildsFlag)} must be a boolean when present`)
    const needs = t && t.needs
    if (!Array.isArray(needs)) {
      problems.push(`${name}: needs must be an array`)
      shaped = false
    } else {
      needs.forEach((n) => {
        if (!ids.has(n)) {
          problems.push(`${name}: needs ${JSON.stringify(n)}, which is not in tasks`)
          shaped = false
        }
      })
    }
    const after = t && t.after
    if (after !== undefined) {
      if (!Array.isArray(after)) {
        problems.push(`${name}: after must be an array when present`)
        shaped = false
      } else {
        after.forEach((n) => {
          if (!ids.has(n)) {
            problems.push(`${name}: after ${JSON.stringify(n)}, which is not in tasks`)
            shaped = false
          }
        })
      }
    }
    const conflicts = t && t.conflicts
    if (conflicts === undefined) unmarked.push(name)
    else if (!Array.isArray(conflicts)) problems.push(`${name}: conflicts must be an array`)
    else conflicts.forEach((n) => { if (!ids.has(n)) problems.push(`${name}: conflicts names ${JSON.stringify(n)}, which is not in tasks`) })
    const files = t && t.files
    if (!Array.isArray(files) || !files.length) problems.push(`${name}: files must be a non-empty array`)
    else files.forEach((f) => { if (!oneLine(f)) problems.push(`${name}: file ${JSON.stringify(f)} is not a one-line path`) })
  })
  if (unmarked.length) {
    problems.push(`no conflicts key on ${unmarked.join(', ')}: the installed tomlctl is too old to say which tasks share files; run \`cargo xtask install tomlctl\` in the dev-tools checkout, emit the args again and relaunch`)
  }
  if (shaped && ids.size === a.tasks.length) {
    const cycle = cycleMembers(a.tasks)
    if (cycle.length) problems.push(`needs and after form a cycle through tasks ${cycle.join(', ')}`)
  }
  return problems
}

const problems = argProblems()
if (problems.length) {
  problems.forEach(fail)
  fail('no agent launched')
  return index([])
}

const notePath = (id) => `docs/flows/${a.slug}/notes/run/task-${id}.md`

const workerPrompt = (t, siblings) => `slug: ${a.slug}
task: ${t.id}
agent: ${WORKERS[t.executor].agentType}
root: ${a.root}
note: ${notePath(t.id)}
siblings: ${siblings.length ? siblings.join(', ') : 'none'}
${t.after && t.after.length ? 'after-premises: check yours before editing\n' : ''}
Fetch your task with the first command, run as given; run the second only when you need a field the view does not print:
- \`tomlctl plan view --slug ${a.slug} --for worker --task ${t.id}\`
- \`tomlctl tasks show ${t.id} --slug ${a.slug} --with spec\`

Carry out this one task as your procedure says, write your note at that path, and return only \`{task, status, note, files_touched, deviations, handover}\`, adding \`needs_files\` when you fail because the task needs files outside its own, and \`drain: true\` when your last act finds a drain request.`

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

// The drain widens a row's `files` with these paths unedited, so each must be
// one repo-relative path that cannot climb out of the repository. Empty and `.`
// segments name nothing, so a trailing or doubled slash is allowed.
const repoRelative = (f) => {
  if (!oneLine(f) || f.trim() !== f || /^[\\/]/.test(f)) return false
  const segments = f.split(/[\\/]/).filter((s) => s !== '' && s !== '.')
  if (!segments.length || segments.includes('..')) return false
  const [first] = segments
  // A drive letter, or the scheme of a URL.
  return !/^[A-Za-z]:/.test(first) && !(segments.length > 1 && first.endsWith(':'))
}
const needsFilesProblem = (ret) => {
  const needs = ret.needs_files
  if (needs === undefined || !needs.length) return null
  if (ret.status !== 'failed') return `returned needs_files with status ${ret.status}; only failed carries it`
  if (needs.length > MAX_NEEDS_FILES) return `returned ${needs.length} needs_files; at most ${MAX_NEEDS_FILES}`
  const bad = needs.find((f) => !repoRelative(f))
  return bad === undefined ? null : `returned needs_files entry ${JSON.stringify(bad)}, not a one-line repo-relative path`
}

const entry = (id, status, fields) => ({ id, status, note: null, error: null, deviations: [], handover: '', needs_files: [], ...fields })

// The thrown text of the first missing-agent-type failure; once set, nothing new starts.
let missingAgent = null

const toEntry = (t, ret) => {
  const expected = notePath(t.id)
  if (ret && ret.thrown !== undefined) {
    if (MISSING_AGENT.test(ret.thrown)) {
      if (missingAgent === null) {
        missingAgent = ret.thrown
        fail(`task ${t.id}: worker agent type not loaded: ${ret.thrown}; no further task started, its row and every unstarted row still read pending`)
      } else {
        log(`task ${t.id}: worker agent type not loaded: ${ret.thrown}`)
      }
      return entry(t.id, 'error', { error: ret.thrown })
    }
    fail(`task ${t.id}: worker failed: ${ret.thrown}; its row may still read in-progress`)
    return entry(t.id, 'error', { error: ret.thrown })
  }
  if (!ret) {
    fail(`task ${t.id}: worker returned nothing; its row may still read in-progress`)
    return entry(t.id, 'no-return', {})
  }
  if (ret.drain === true && !drained) {
    drained = true
    log(`task ${t.id} returned drain: true; no further task starts, the tasks in flight finish`)
  }
  collectEscalation(`task ${t.id}`, { task: t.id }, ret)
  if (ret.task !== t.id) {
    const error = `returned task ${ret.task}; expected ${t.id}`
    fail(`task ${t.id}: worker ${error}`)
    return entry(t.id, 'mismatch', { error })
  }
  const needsProblem = needsFilesProblem(ret)
  if (needsProblem) fail(`task ${t.id}: worker ${needsProblem}; needs_files dropped`)
  const fields = {
    deviations: ret.deviations,
    handover: ret.handover,
    needs_files: needsProblem ? [] : ret.needs_files || [],
    error: needsProblem,
  }
  const fault = noteFault(ret.note, expected)
  if (fault === 'no-note') {
    const error = 'wrote no note'
    fail(`task ${t.id}: worker ${error}`)
    return entry(t.id, ret.status, { ...fields, error })
  }
  if (fault) {
    const error = `returned note ${ret.note}; expected ${expected}`
    fail(`task ${t.id}: worker ${error}`)
    return entry(t.id, ret.status, { ...fields, note: ret.note, error })
  }
  return entry(t.id, ret.status, { ...fields, note: expected })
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

const results = new Map()
let pending = a.tasks.slice()

// Marks every pending task behind a non-`done` result, to a fixpoint, since a
// blocked task blocks its own dependents in turn.
const settleBlocked = () => {
  let changed = true
  while (changed) {
    changed = false
    pending = pending.filter((t) => {
      const behind = gates(t).filter((n) => results.has(n) && results.get(n).status !== 'done')
      if (!behind.length) return true
      const named = behind.map((n) => `${n} (${results.get(n).status})`).join(', ')
      log(`task ${t.id}: blocked behind task ${named}; not dispatched`)
      results.set(t.id, entry(t.id, 'blocked', {}))
      changed = true
      return false
    })
  }
}

// id -> { t, run }, where `run` resolves to { t, ret } and never rejects.
const inFlight = new Map()
// The ids no worker may start on while the in-flight tasks hold their files.
const heldIds = () => new Set([...inFlight.values()].flatMap((r) => r.t.conflicts))

const COMPILE_CAP = a.max_compile_parallel === undefined ? Infinity : a.max_compile_parallel
// Slash-normalised and case-folded, since `Cargo.toml` and `cargo.toml` name one
// file on a case-insensitive filesystem.
const fileKey = (f) => f.replace(/\\/g, '/').toLowerCase()
const compiles = (t) => t.files.some((f) => /(\.rs|(^|\/)cargo\.toml)$/.test(fileKey(f)))
const compilingInFlight = () => [...inFlight.values()].filter((r) => compiles(r.t)).length

const BUILD_CAP = a.max_build_parallel === undefined ? DEFAULT_BUILD_PARALLEL : a.max_build_parallel
const builds = (t) => t.builds === true
const buildingInFlight = () => [...inFlight.values()].filter((r) => builds(r.t)).length

const isDone = (id) => results.has(id) && results.get(id).status === 'done'
const canStart = (t) => gates(t).every(isDone)
  && !heldIds().has(t.id)
  && (!compiles(t) || compilingInFlight() < COMPILE_CAP)
  && (!builds(t) || buildingInFlight() < BUILD_CAP)

const byId = new Map(a.tasks.map((t) => [t.id, t]))
const waitsOn = (s, id, seen = new Set()) => gates(s).some((n) => {
  if (n === id) return true
  if (seen.has(n)) return false
  seen.add(n)
  return waitsOn(byId.get(n), id, seen)
})

// The files other workers can hold while `t` runs, without its own. What `t`
// waits on is done before it starts, so no such task is pending or in flight.
const siblingFiles = (t) => {
  const beside = pending.filter((p) => !t.conflicts.includes(p.id) && !waitsOn(p, t.id))
  const running = [...inFlight.values()].map((r) => r.t)
  // A folder entry holds every path beneath it.
  const own = t.files.map((f) => fileKey(f).replace(/\/$/, ''))
  const isOwn = (f) => own.some((o) => fileKey(f).replace(/\/$/, '') === o || fileKey(f).startsWith(`${o}/`))
  return [...beside, ...running].flatMap((s) => s.files).filter((f) => !isOwn(f))
}

const start = (t) => {
  pending = pending.filter((p) => p.id !== t.id)
  const siblings = siblingFiles(t)
  log(`pool: task ${t.id} started`)
  const worker = WORKERS[t.executor]
  const run = caught(() => agent(workerPrompt(t, siblings), {
    agentType: worker.agentType,
    schema: RETURN_SCHEMA,
    label: `${agentLabel(`task ${t.id}`, t.title)} (${t.executor})`,
    phase: 'Run',
  })).then((ret) => ({ t, ret }))
  inFlight.set(t.id, { t, run })
}

phase(`implement ${a.milestone}`)
phase('Run')
settleBlocked()
while (pending.length || inFlight.size) {
  if (missingAgent !== null) {
    if (!inFlight.size) {
      pending.forEach((t) => {
        log(`task ${t.id}: not started, the worker agent type is not loaded`)
        results.set(t.id, entry(t.id, 'blocked', {}))
      })
      break
    }
  } else if (drained) {
    if (!inFlight.size) {
      pending.forEach((t) => {
        log(`task ${t.id}: held, a drain was requested before it started`)
        results.set(t.id, entry(t.id, 'held', {}))
      })
      break
    }
  } else {
    for (const t of pending.slice()) {
      if (canStart(t)) start(t)
    }
  }
  if (!inFlight.size) {
    fail(`no task of ${pending.map((t) => t.id).join(', ')} could start; none was dispatched`)
    pending.forEach((t) => results.set(t.id, entry(t.id, 'blocked', {})))
    break
  }
  const { t, ret } = await Promise.race([...inFlight.values()].map((r) => r.run))
  inFlight.delete(t.id)
  results.set(t.id, toEntry(t, ret))
  settleBlocked()
}

return index(a.tasks.map((t) => results.get(t.id)))
