export const meta = {
  name: 'review-pipeline',
  description: 'Run one review wave: one agent per cell, then route each finding to its verifier or pooled checker',
  whenToUse: 'Launched by the review-engine skill at stage 4 with the run, wave, cells and schemas as args, or before the gate of an apply milestone with mode reproduce and the flow, milestone, round and units as args; not for direct use',
  phases: [
    { title: 'Cells', detail: 'one review-finder, review-finder-cf, review-sweeper or plan-executor per cell; each writes and seals its cell' },
    { title: 'Verify', detail: 'review-verifier per routed finding (panel: three seats), per-cell minor-defect and cleanup batches (and defect batches under batch_defects), pooled review-checker batches' },
    { title: 'Reproduce', detail: 'reproduce mode only: pooled review-checker batches for checker-routed apply tasks, and one review-verifier per other task or per task the checker leaves unsettled, recording whether each finding it fixed still reproduces' },
  ],
}

// Agents persist their own findings and verdicts in the store, so this returns
// only an index: per-cell counts, the number of agents launched, and each
// escalation's text, last so a truncated result loses those texts first. Only cell
// prompts are built from `args` alone: verifier and checker prompts embed the
// finding ids agents return, and checker batches fill in completion order, so a
// same-args relaunch can miss the journal from the first reshuffled batch. Store
// writes are idempotent either way. The review-engine skill's
// references/agent-waves.md states what recovery costs.
const SCRIPT_VERSION = '6'
const CELL_AGENTS = ['review-finder', 'review-finder-cf', 'review-sweeper', 'plan-executor']
// The context-free correctness cell runs without the pack, so its prompt omits the `pack:` line.
const CONTEXT_FREE_AGENT = 'review-finder-cf'
const CHECKER_BATCH = 20
const PANEL_SEATS = 3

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
/*
<!-- SHARED-BLOCK:workflow-review-args START -->
*/
const FINDING = /^F[1-9][0-9]*$/
// Only what the verifier's own procedure leaves to a dispatch: the ids, the store, who records and what returns.
const verifierAsk = (ids, storeFlag, { batch, seat } = {}) => `Fetch ${batch ? 'each finding' : 'the finding'} with \`tomlctl review show ${ids.join(',')} --for verifier ${storeFlag}\`, verify ${batch ? 'each' : 'it'} as your procedure says, and record ${batch ? 'each verdict' : 'the verdict'} with \`tomlctl review verdict\` using \`${seat ? `--by panel --seat ${seat}` : '--by verifier'}\`. Return ${batch ? 'one verdict-return object per finding under `verdicts`' : 'the verdict-return object'}.`
/*
<!-- SHARED-BLOCK:workflow-review-args END -->
*/
/*
<!-- SHARED-BLOCK:workflow-milestone-id START -->
*/
const MILESTONE_ID = /^[A-Za-z0-9][A-Za-z0-9-]*$/
/*
<!-- SHARED-BLOCK:workflow-milestone-id END -->
*/
// Incremented beside every dispatch, so the count matches the launches the run paid for.
let agents = 0

const a = args || {}

// `flag` goes into the shell commands the prompts carry, so it is null unless the value is a slug.
const readStore = (store) => {
  const { slug, scope } = store || {}
  if ((slug === undefined) === (scope === undefined)) return { flag: null, problem: 'store must hold exactly one of slug or scope' }
  const key = slug !== undefined ? 'slug' : 'scope'
  if (!matches(SLUG, store[key])) return { flag: null, problem: `store.${key} does not match ${SLUG.source}` }
  return { flag: `--${key} ${store[key]}`, problem: null }
}

// Reproduce mode runs no cells, takes no pack and no schemas, and returns its own
// index; the store's reproductions, not this return, are what the engine acts on.
if (a.mode === 'reproduce') {
  const TASK_REF = /^[a-z0-9_-]+$/
  const REPRODUCE_VERDICTS = ['gone', 'reproduces', 'unsettled']
  const CHECKER_VERDICTS = ['gone', 'unsettled']
  const UNIT_ROUTES = ['verifier', 'checker']

  const { flag: rStoreFlag, problem: storeProblem } = readStore(a.store)
  const units = Array.isArray(a.units) ? a.units : []
  const reproduceIndex = (unitRows) => ({ mode: 'reproduce', units: unitRows, agents, errors, script_version: SCRIPT_VERSION })

  const problems = []
  if (!oneLine(a.run_dir)) problems.push('run_dir must be one non-empty line')
  if (storeProblem) problems.push(storeProblem)
  if (!matches(SLUG, a.flow)) problems.push(`flow ${JSON.stringify(a.flow)} does not match ${SLUG.source}`)
  if (!matches(MILESTONE_ID, a.milestone)) problems.push(`milestone ${JSON.stringify(a.milestone)} does not match ${MILESTONE_ID.source}`)
  if (!Number.isInteger(a.round) || a.round < 1) problems.push(`round ${JSON.stringify(a.round)} is not a positive integer`)
  if (!Array.isArray(a.units) || !units.length) problems.push('units must be a non-empty array')
  const seenTasks = new Set()
  units.forEach((u, i) => {
    if (!u || typeof u !== 'object') { problems.push(`units[${i}] is not an object`); return }
    if (!matches(TASK_REF, u.task)) problems.push(`units[${i}].task ${JSON.stringify(u.task)} does not match ${TASK_REF.source}`)
    else if (seenTasks.has(u.task)) problems.push(`units[${i}].task ${u.task} appears twice`)
    else seenTasks.add(u.task)
    if (!Array.isArray(u.files) || !u.files.every(oneLine)) problems.push(`units[${i}].files must be an array of one-line paths`)
    if (!Array.isArray(u.findings) || !u.findings.length || !u.findings.every((f) => matches(FINDING, f))) {
      problems.push(`units[${i}].findings must be a non-empty array of ids matching ${FINDING.source}`)
    }
    if (u.route != null && !UNIT_ROUTES.includes(u.route)) problems.push(`units[${i}].route ${JSON.stringify(u.route)} is not one of ${UNIT_ROUTES.join(', ')}`)
  })
  if (problems.length) {
    problems.forEach(fail)
    fail('no agent launched')
    return reproduceIndex([])
  }

  const rRunDir = a.run_dir.replace(/[\\/]+$/, '')
  // A flow-bound store carries the `ledger:` line, which agent correlation reads at column 0.
  const rLedger = a.store.slug !== undefined ? `ledger: .claude/flows/${a.store.slug}/review.toml\n` : ''
  const unitSchema = {
    type: 'object',
    properties: {
      task: { type: 'string' },
      reproductions: {
        type: 'array',
        items: {
          type: 'object',
          properties: { finding: { type: 'string' }, verdict: { type: 'string', enum: REPRODUCE_VERDICTS } },
          required: ['finding', 'verdict'],
          additionalProperties: false,
        },
      },
    },
    required: ['task', 'reproductions'],
    additionalProperties: false,
  }

  const reproducePrompt = (u) => {
    const payload = `${rRunDir}/payloads/reproduce-${u.task}.ndjson`
    return `${rLedger}mode: reproduce
store: ${rStoreFlag}
flow: ${a.flow}
milestone: ${a.milestone}
round: ${a.round}
task: ${u.task}
files: ${u.files.length ? u.files.join(', ') : 'none'}
findings: ${u.findings.join(', ')}
run directory: ${rRunDir}

The apply task \`${u.task}\` has landed a fix for each finding above. Read them with \`tomlctl review show ${u.findings.join(',')} ${rStoreFlag} --for implementer\`, then judge against the working tree, as it stands now, whether each still reproduces: \`gone\` when the cited failure or cleanup can no longer occur, \`reproduces\` when it still can, \`unsettled\` when the decisive check is out of reach. Write one JSON line per finding to \`${payload}\` with the keys finding, flow (\`${a.flow}\`), milestone (\`${a.milestone}\`), round (${a.round}), task (\`${u.task}\`), verdict, by (\`verifier\`) and citation (a file:line or a command and its decisive output), and record them with \`tomlctl review reproduce ${rStoreFlag} --ndjson ${payload}\`. Change no other file: no source edit, no other store write. Return \`{task, reproductions: [{finding, verdict}]}\` for this task.`
  }

  const checkerSchema = {
    type: 'object',
    properties: {
      reproductions: {
        type: 'array',
        items: {
          type: 'object',
          properties: { finding: { type: 'string' }, verdict: { type: 'string', enum: CHECKER_VERDICTS } },
          required: ['finding', 'verdict'],
          additionalProperties: false,
        },
      },
    },
    required: ['reproductions'],
    additionalProperties: false,
  }

  const taskOf = new Map()
  units.forEach((u) => u.findings.forEach((id) => taskOf.set(id, u.task)))

  const checkerReproducePrompt = (ids, batch) => {
    const payload = `${rRunDir}/payloads/reproduce-checker-${batch}.ndjson`
    return `${rLedger}mode: reproduce
store: ${rStoreFlag}
flow: ${a.flow}
milestone: ${a.milestone}
round: ${a.round}
run directory: ${rRunDir}
batch: ${batch}
findings: ${ids.join(', ')}

An apply task has landed a fix for each finding above; the task that fixed each is ${ids.map((id) => `${id} \`${taskOf.get(id)}\``).join(', ')}. Read them with \`tomlctl review show ${ids.join(',')} ${rStoreFlag} --for checker\`, then judge against the working tree, as it stands now, whether each still reproduces: \`gone\` only when the finding's \`old\` text is absent at its anchor, \`unsettled\` otherwise. Write one JSON line per \`gone\` finding and none for an \`unsettled\` one to \`${payload}\` with the keys finding, flow (\`${a.flow}\`), milestone (\`${a.milestone}\`), round (${a.round}), task (the task named above for it), verdict, by (\`checker\`) and citation (a file:line or a command and its decisive output), and record them with \`tomlctl review reproduce ${rStoreFlag} --ndjson ${payload}\`. Change no other file: no source edit, no other store write. Return \`{reproductions: [{finding, verdict}]}\`, one entry per finding above.`
  }

  const runUnit = async (u) => {
    agents++
    let ret
    try {
      ret = await agent(reproducePrompt(u), { agentType: 'review-verifier', schema: unitSchema, label: `reproduce ${u.task}`, phase: 'Reproduce' })
    } catch (e) {
      const error = String((e && e.message) || e)
      fail(`reproduce ${u.task}: ${error}`)
      return { task: u.task, status: 'error', reproductions: [], error }
    }
    if (!ret) {
      fail(`reproduce ${u.task}: agent returned nothing; ${u.findings.join(', ')} unchecked`)
      return { task: u.task, status: 'no-return', reproductions: [], error: null }
    }
    const list = Array.isArray(ret.reproductions) ? ret.reproductions.filter((r) => r && u.findings.includes(r.finding)) : []
    const lost = u.findings.filter((id) => !list.some((r) => r.finding === id))
    const problemsOf = [
      ret.task !== u.task ? `returned task ${JSON.stringify(ret.task)}` : null,
      lost.length ? `no reproduction returned for ${lost.join(', ')}` : null,
    ].filter(Boolean)
    if (problemsOf.length) {
      const error = problemsOf.join('; ')
      fail(`reproduce ${u.task}: ${error}`)
      return { task: u.task, status: 'error', reproductions: list, error }
    }
    return { task: u.task, status: 'ok', reproductions: list, error: null }
  }

  // A checker batch can only settle a finding as gone; a unit with any finding it
  // leaves unsettled, or does not return, goes whole to a verifier.
  const runCheckerBatch = async (ids, batch) => {
    agents++
    let ret
    try {
      ret = await agent(checkerReproducePrompt(ids, batch), { agentType: 'review-checker', schema: checkerSchema, label: `reproduce check batch ${batch} x${ids.length}`, phase: 'Reproduce' })
    } catch (e) {
      log(`reproduce check batch ${batch}: ${String((e && e.message) || e)}; ${ids.join(', ')} → review-verifier`)
      return []
    }
    if (!ret) {
      log(`reproduce check batch ${batch}: agent returned nothing; ${ids.join(', ')} → review-verifier`)
      return []
    }
    return Array.isArray(ret.reproductions) ? ret.reproductions.filter((r) => r && ids.includes(r.finding)) : []
  }

  const runCheckerUnits = async (checkerUnits) => {
    const ids = [...new Set(checkerUnits.flatMap((u) => u.findings))]
    const batches = []
    for (let i = 0; i < ids.length; i += CHECKER_BATCH) batches.push(ids.slice(i, i + CHECKER_BATCH))
    const results = await parallel(batches.map((b, i) => () => runCheckerBatch(b, i + 1)))
    const gone = new Set()
    for (const list of results) for (const r of list || []) if (r.verdict === 'gone') gone.add(r.finding)
    return parallel(checkerUnits.map((u) => async () => {
      const left = u.findings.filter((id) => !gone.has(id))
      if (!left.length) return { task: u.task, status: 'ok', reproductions: u.findings.map((finding) => ({ finding, verdict: 'gone' })), error: null }
      log(`reproduce ${u.task}: ${left.join(', ')} not settled gone by the checker → review-verifier`)
      return runUnit(u)
    }))
  }

  phase(`reproduce ${a.milestone}`)
  phase('Reproduce')
  const isChecker = (u) => u.route === 'checker'
  const verifierUnits = units.filter((u) => !isChecker(u))
  const checkerUnits = units.filter(isChecker)
  const [verifierRows, checkerRows] = await Promise.all([
    verifierUnits.length ? parallel(verifierUnits.map((u) => () => runUnit(u))) : Promise.resolve([]),
    checkerUnits.length ? runCheckerUnits(checkerUnits) : Promise.resolve([]),
  ])
  const byTask = new Map()
  verifierUnits.forEach((u, i) => byTask.set(u.task, verifierRows[i]))
  checkerUnits.forEach((u, i) => byTask.set(u.task, checkerRows[i]))
  return reproduceIndex(units.map((u) => byTask.get(u.task) || { task: u.task, status: 'error', reproductions: [], error: 'unit did not settle' }))
}

// Finding id to the summary its cell returned, for the labels of the agents that check it.
const summaries = new Map()
// Only a parent script asks for `summaries`: a conversation reads a capped result.
const index = (cells, verified) => ({
  run: a.run || null,
  wave: a.wave ?? null,
  cells,
  verified,
  agents,
  errors,
  script_version: SCRIPT_VERSION,
  ...(a.with_summaries === true ? { summaries: Object.fromEntries(summaries) } : {}),
  escalations,
})

const { flag: storeFlag, problem: storeProblem } = readStore(a.store)
const schemas = a.schemas || {}
const batchDefects = a.batch_defects === true
const mechanicalLenses =Array.isArray(a.mechanical_lenses) ? a.mechanical_lenses.filter((l) => typeof l === 'string' && l) : []
const missing = ['run', 'wave', 'depth', 'pack_path'].filter((k) => a[k] === undefined || a[k] === null || a[k] === '')
if (!Array.isArray(a.cells)) missing.push('cells')
if (!schemas.cell_return) missing.push('schemas.cell_return')
if (!schemas.verdict_return) missing.push('schemas.verdict_return')
if (missing.length || storeProblem) {
  fail([missing.length ? `args missing ${missing.join(', ')}` : null, storeProblem, 'no agent launched'].filter(Boolean).join('; '))
  return index([], 0)
}

const runDir = a.pack_path.replace(/[\\/][^\\/]*$/, '')
// A flow-bound run carries the `ledger:` line, which agent correlation reads at column 0.
const preambleLines = (withPack) => [
  a.ledger_line ? a.ledger_line.replace(/^\s+/, '') : null,
  `run: ${a.run}`,
  `wave: ${a.wave}`,
  `store: ${storeFlag}`,
  withPack ? `pack: ${a.pack_path}` : null,
  `run directory: ${runDir}`,
].filter(Boolean).join('\n')
const preamble = preambleLines(true)

const batchSchema = {
  type: 'object',
  properties: { verdicts: { type: 'array', items: schemas.verdict_return } },
  required: ['verdicts'],
}

const cellPrompt = (cell) => `${preambleLines(cell.agentType !== CONTEXT_FREE_AGENT)}
cell: ${cell.id}

Fetch your assignment with \`tomlctl review show ${cell.id} --for finder ${storeFlag}\`, then run the cell as your procedure says: write its full finding set with one \`tomlctl review add --run ${a.run} --cell ${cell.id} ${storeFlag}\` call, seal it with \`tomlctl review cover ${cell.id}\`, and return the cell-return object \`review add\` printed.`

// A batch name doubles as the agent's payload file name. It holds only a cell id,
// or the wave and a launch count, so a relaunch can reuse a name for different rows.
const verifierPrompt = (ids, seat, batch) => `${preamble}
findings: ${ids.join(', ')}
${batch ? `batch: ${batch}\n` : ''}${seat ? `panel seat: ${seat} of ${PANEL_SEATS}\n` : ''}
${verifierAsk(ids, storeFlag, { batch, seat })}`

// The checker may refute only a sweeper cell's row or a cleanup row in a mechanical
// lens, and its projection carries neither the cell nor the lens's mode.
const checkerPrompt = (ids, batch, sweeperIds) => `${preamble}
findings: ${ids.join(', ')}
batch: ${batch}
sweeper rows: ${sweeperIds.length ? sweeperIds.join(', ') : 'none'}
mechanical lenses: ${mechanicalLenses.length ? mechanicalLenses.join(', ') : 'none'}

Fetch the rows with \`tomlctl review show ${ids.join(',')} --for checker ${storeFlag}\`, check each by your predicates, and record each verdict with \`tomlctl review verdict --by checker\`. Return one verdict-return object per finding under \`verdicts\`.`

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

const verifiedIds = new Set()
const record = (expected, ret, label) => {
  if (ret && ret.thrown !== undefined) { fail(`${label}: ${ret.thrown}; ${expected.join(', ')} left unverified`); return [] }
  if (!ret) { fail(`${label}: agent returned nothing; ${expected.join(', ')} left unverified`); return [] }
  const list = Array.isArray(ret.verdicts) ? ret.verdicts : [ret]
  const seen = new Set()
  for (const v of list) {
    if (!v || !v.finding) continue
    seen.add(v.finding)
    if (v.verdict && v.verdict !== 'unsettled') verifiedIds.add(v.finding)
  }
  const lost = expected.filter((id) => !seen.has(id))
  if (lost.length) fail(`${label}: no verdict returned for ${lost.join(', ')}`)
  return list
}

const verifyOne = async (id) => {
  agents++
  const ret = await caught(() => agent(verifierPrompt([id]), { agentType: 'review-verifier', schema: schemas.verdict_return, label: agentLabel(`verify ${id}`, summaries.get(id)), phase: 'Verify' }))
  record([id], ret, `verify ${id}`)
}

const verifyPanel = (id) => parallel(Array.from({ length: PANEL_SEATS }, (_, i) => async () => {
  agents++
  const ret = await caught(() => agent(verifierPrompt([id], i + 1), { agentType: 'review-verifier', schema: schemas.verdict_return, label: agentLabel(`panel ${id} seat ${i + 1}`, summaries.get(id)), phase: 'Verify' }))
  record([id], ret, `panel ${id} seat ${i + 1}`)
}))

const verifyBatch = async (cellId, ids, kind) => {
  agents++
  const ret = await caught(() => agent(verifierPrompt(ids, null, `verify-${cellId}-${kind}`), { agentType: 'review-verifier', schema: batchSchema, label: `verify ${cellId} ${kind} x${ids.length}`, phase: 'Verify' }))
  record(ids, ret, `verify ${cellId} ${kind} batch`)
}

// Checker rows are pooled across cells: a batch launches as soon as the pool
// holds CHECKER_BATCH rows, and the remainder flushes once every cell is done.
const pool = []
const checkerRuns = []
let checkerBatches = 0
const launchChecker = (rows) => {
  const n = ++checkerBatches
  const ids = rows.map((r) => r.id)
  const sweeperIds = rows.filter((r) => r.agentType === 'review-sweeper').map((r) => r.id)
  checkerRuns.push((async () => {
    agents++
    const ret = await caught(() => agent(checkerPrompt(ids, `check-${a.wave}-${n}`, sweeperIds), { agentType: 'review-checker', schema: batchSchema, label: `check batch ${n} x${ids.length}`, phase: 'Verify' }))
    const list = record(ids, ret, `check batch ${n}`)
    const reroute = new Set()
    for (const v of list) {
      if (!v || !v.finding) continue
      if (Array.isArray(v.reroute)) v.reroute.forEach((id) => reroute.add(id))
      else if (v.reroute || v.verdict === 'unsettled') reroute.add(v.finding)
    }
    if (reroute.size) {
      log(`check batch ${n}: ${reroute.size} unsettled → review-verifier (${[...reroute].join(', ')})`)
      await parallel([...reroute].map((id) => () => verifyOne(id)))
    }
  })())
}
const poolChecker = (ids, agentType) => {
  pool.push(...ids.map((id) => ({ id, agentType })))
  while (pool.length >= CHECKER_BATCH) launchChecker(pool.splice(0, CHECKER_BATCH))
}

// `slice` and `lenses` are optional and only name the cell for a reader; the store
// holds both. The slice leads because cells often share lenses and the label is cut.
const cellLabel = (cell) => {
  const lenses = Array.isArray(cell.lenses) ? cell.lenses.join(', ') : ''
  const slice = typeof cell.slice === 'string' ? cell.slice.trim() : ''
  const subject = [slice, lenses].filter(Boolean).join(': ')
  return subject ? agentLabel(`cell ${cell.id}`, subject) : `cell ${cell.id} ${cell.agentType}`
}

const runCell = async (cell) => {
  if (!cell || !cell.id || !CELL_AGENTS.includes(cell.agentType)) {
    fail(`skipped cell ${cell && cell.id ? cell.id : '(no id)'}: agentType ${cell && cell.agentType ? cell.agentType : '(none)'} is not one of ${CELL_AGENTS.join(', ')}`)
    return { skipped: true }
  }
  agents++
  const ret = await caught(() => agent(cellPrompt(cell), { agentType: cell.agentType, schema: schemas.cell_return, label: cellLabel(cell), phase: 'Cells' }))
  if (ret && ret.thrown !== undefined) fail(`cell ${cell.id}: ${ret.thrown}; the digest shows whether it sealed`)
  if (!ret) fail(`cell ${cell.id}: agent returned nothing; the digest shows whether it sealed`)
  return ret
}

const routeCell = async (ret, cell) => {
  const id = cell && cell.id ? cell.id : null
  if (ret && ret.skipped) return { id, status: 'skipped', findings: 0 }
  if (!ret) return { id, status: 'no-return', findings: 0 }
  if (ret.thrown !== undefined) return { id, status: 'error', findings: 0 }
  const findings = Array.isArray(ret.findings) ? ret.findings : []
  const before = escalations.length
  collectEscalation(`cell ${cell.id}`, { cell: cell.id }, ret)
  const escalated = escalations.length - before
  if (ret.status && ret.status !== 'covered') log(`cell ${cell.id} sealed ${ret.status}`)

  const singles = []
  const defects = []
  const panels = []
  const minors = []
  const cleanups = []
  const checks = []
  for (const f of findings) {
    if (!f || !f.id) continue
    if (typeof f.summary === 'string') summaries.set(f.id, f.summary)
    if (f.route === 'panel') panels.push(f.id)
    else if (f.route === 'checker') checks.push(f.id)
    else if (f.route === 'verifier') {
      if (f.kind === 'cleanup') cleanups.push(f.id)
      else if (f.kind === 'defect' && f.severity === 'minor' && a.depth !== 'deep') minors.push(f.id)
      // A row carrying same_as stays single: only a single verdict can strike the link.
      else if (batchDefects && f.kind === 'defect' && f.same_as !== true) defects.push(f.id)
      else singles.push(f.id)
    } else if (f.route && f.route !== 'none') fail(`cell ${cell.id}: ${f.id} has unknown route ${f.route}; left unverified`)
  }
  if (checks.length) poolChecker(checks, cell.agentType)
  if (cleanups.length === 1) singles.push(cleanups.pop())
  if (defects.length === 1) singles.push(defects.pop())

  const work = [
    ...singles.map((id) => () => verifyOne(id)),
    ...panels.map((id) => () => verifyPanel(id)),
    ...(defects.length ? [() => verifyBatch(cell.id, defects, 'defect')] : []),
    ...(minors.length ? [() => verifyBatch(cell.id, minors, 'minor')] : []),
    ...(cleanups.length ? [() => verifyBatch(cell.id, cleanups, 'cleanup')] : []),
  ]
  if (work.length) await parallel(work)
  return { id: cell.id, status: ret.status || null, findings: findings.length, escalated }
}

phase(`review wave ${a.wave}`)
phase('Cells')
const cells = await pipeline(a.cells, runCell, routeCell)

phase('Verify')
if (pool.length) launchChecker(pool.splice(0))
await Promise.all(checkerRuns)

return index(cells.map((c, i) => c || { id: a.cells[i] && a.cells[i].id ? a.cells[i].id : null, status: 'error', findings: 0 }), verifiedIds.size)
