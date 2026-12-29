// Runs the saved Workflow scripts review-pipeline.js, plan-review.js,
// plan-investigate.js, plan-prove.js and implement-milestone.js under
// stubbed runtime globals.
//
// Stub semantics, matching the Workflow runtime's documented behaviour:
// - `agent(prompt, opts)` returns the canned object a test's responder picks by
//   `opts.agentType` or `opts.label`, or null for a dead agent; a responder that
//   throws makes the call reject. In deferred mode it instead returns a promise
//   the test settles by hand, and records the call as started when it is made.
// - `parallel(thunks)` resolves every thunk, turns one that throws into null,
//   and never rejects.
// - `pipeline(items, ...stages)` passes `(previous, item, index)` to each stage,
//   the item itself standing as `previous` for the first, and turns an item
//   whose stage throws into null.
// - `workflow(name, args)` runs the named loaded script with the same stubs and
//   throws on an unknown name.
// - `phase` and `log` only record.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './load.mjs'

const SCRIPTS = {
  'review-pipeline': load('review-pipeline.js').script,
  'plan-review': load('plan-review.js').script,
  'implement-milestone': load('implement-milestone.js').script,
  'plan-investigate': load('plan-investigate.js').script,
  'plan-prove': load('plan-prove.js').script,
}

const settle = async (run) => {
  try {
    return await run()
  } catch {
    return null
  }
}

const runtime = (respond, { deferred = false } = {}) => {
  const calls = []
  const phases = []
  const logs = []
  const agent = (prompt, opts) => {
    const call = { prompt, opts, settled: false }
    calls.push(call)
    if (deferred) {
      return new Promise((resolve, reject) => {
        call.resolve = (value) => { call.settled = true; resolve(value) }
        call.reject = (error) => { call.settled = true; reject(error) }
      })
    }
    return (async () => {
      try {
        return respond(prompt, opts)
      } finally {
        call.settled = true
      }
    })()
  }
  const parallel = (thunks) => Promise.all(thunks.map(settle))
  const pipeline = (items, ...stages) => Promise.all(items.map((item, index) => settle(async () => {
    let previous = item
    for (const stage of stages) previous = await stage(previous, item, index)
    return previous
  })))
  const phase = (title) => { phases.push(title) }
  const log = (msg) => { logs.push(msg) }
  const workflow = (name, childArgs) => {
    if (!Object.prototype.hasOwnProperty.call(SCRIPTS, name)) throw new Error(`unknown workflow ${name}`)
    return SCRIPTS[name](childArgs, agent, parallel, pipeline, phase, log, workflow)
  }
  const run = (name, scriptArgs) => workflow(name, scriptArgs)
  return { run, calls, phases, logs }
}

const lineOf = (prompt, key) => {
  const m = prompt.match(new RegExp(`^${key}: (.*)$`, 'm'))
  return m ? m[1] : null
}
const idsOf = (prompt) => (lineOf(prompt, 'findings') || '').split(', ').filter(Boolean)
const labels = (calls, prefix) => calls.map((c) => c.opts.label).filter((l) => l.startsWith(prefix))
const confirmed = (finding) => ({ finding, verdict: 'confirmed' })

// Verifiers confirm every finding they are given; checkers refute unless the test
// says otherwise; a cell returns the test's canned return for its id.
const reviewResponder = (cellReturns, { checker, verifier } = {}) => (prompt, opts) => {
  if (opts.label.startsWith('cell ')) {
    const ret = cellReturns[opts.label.split(' ')[1]]
    if (ret instanceof Error) throw ret
    return ret === undefined ? { status: 'covered', findings: [] } : ret
  }
  const ids = idsOf(prompt)
  if (opts.agentType === 'review-checker') {
    return checker ? checker(ids) : { verdicts: ids.map((finding) => ({ finding, verdict: 'refuted' })) }
  }
  if (opts.agentType === 'review-verifier') {
    if (verifier) return verifier(ids, prompt, opts)
    return /^batch: /m.test(prompt) ? { verdicts: ids.map(confirmed) } : confirmed(ids[0])
  }
  throw new Error(`no canned return for ${opts.agentType} (${opts.label})`)
}

const SCHEMAS = { cell_return: { type: 'object' }, verdict_return: { type: 'object' } }

const reviewArgs = (extra) => ({
  run: 'U1',
  wave: 1,
  depth: 'standard',
  pack_path: '/runs/U1/pack.md',
  cells: [{ id: 'C1', agentType: 'review-finder' }],
  store: { slug: 'demo' },
  schemas: SCHEMAS,
  ...extra,
})

const finding = (id, fields) => ({ id, route: 'verifier', kind: 'defect', severity: 'major', ...fields })

test('review-pipeline: a wave with a cell, a panel, a minor batch and a checker pool with one reroute counts every launch', async () => {
  const rt = runtime(reviewResponder(
    {
      C1: {
        status: 'covered',
        findings: [
          finding('F2', { route: 'panel' }),
          finding('F3', { severity: 'minor' }),
          finding('F4', { severity: 'minor' }),
          finding('F5', { route: 'checker', kind: 'cleanup' }),
        ],
      },
    },
    { checker: (ids) => ({ verdicts: ids.map((f) => ({ finding: f, verdict: 'unsettled' })) }) },
  ))
  const out = await rt.run('review-pipeline', reviewArgs())
  // cell 1 + panel 3 + minor batch 1 + checker 1 + reroute 1
  assert.equal(out.agents, 7)
  assert.equal(rt.calls.length, out.agents)
  assert.equal(labels(rt.calls, 'panel F2').length, 3)
  assert.deepEqual(labels(rt.calls, 'verify C1 minor'), ['verify C1 minor x2'])
  assert.deepEqual(labels(rt.calls, 'check batch'), ['check batch 1 x1'])
  assert.deepEqual(labels(rt.calls, 'verify F5'), ['verify F5'])
  assert.equal(out.verified, 4)
  assert.deepEqual(out.errors, [])
  assert.deepEqual(out.cells, [{ id: 'C1', status: 'covered', findings: 4, escalated: 0 }])
})

// An escalation of one repeated character, as a script returns it once it is over the limit.
const cutText = (char) => `${char.repeat(1994)} [cut]`

test('review-pipeline: an escalation that is cut ends in a mark, and a blank one in a list is dropped', async () => {
  const escalate = ['x'.repeat(2500), ' short ', '  ', null, { lens: 'auth' }, 'w'.repeat(2000)]
  const rt = runtime(reviewResponder({ C1: { status: 'covered', findings: [], escalate } }))
  const out = await rt.run('review-pipeline', reviewArgs())
  assert.equal(cutText('x').length, 2000)
  assert.deepEqual(out.escalations.map((e) => e.text), [cutText('x'), 'short', '{"lens":"auth"}', 'w'.repeat(2000)])
  assert.ok(out.escalations.every((e) => e.cell === 'C1'))
  assert.equal(out.cells[0].escalated, 4)
})

test('review-pipeline: batch_defects batches two singles and keeps a same_as row single', async () => {
  const findings = [finding('F1'), finding('F2'), finding('F3', { same_as: true })]
  const batched = runtime(reviewResponder({ C1: { status: 'covered', findings } }))
  const out = await batched.run('review-pipeline', reviewArgs({ batch_defects: true }))
  assert.equal(out.agents, 3)
  const batch = batched.calls.find((c) => c.opts.label === 'verify C1 defect x2')
  assert.ok(batch, 'one defect batch for the cell')
  assert.deepEqual(idsOf(batch.prompt), ['F1', 'F2'])
  assert.deepEqual(labels(batched.calls, 'verify F'), ['verify F3'])
  assert.equal(out.verified, 3)

  const unbatched = runtime(reviewResponder({ C1: { status: 'covered', findings } }))
  const plain = await unbatched.run('review-pipeline', reviewArgs())
  assert.deepEqual(labels(unbatched.calls, 'verify ').sort(), ['verify F1', 'verify F2', 'verify F3'])
  assert.equal(plain.agents, 4)
})

test('review-pipeline: a minor defect or a cleanup carrying same_as stays out of its batch', async () => {
  for (const [kind, fields] of [['minor', { severity: 'minor' }], ['cleanup', { kind: 'cleanup' }]]) {
    const findings = [finding('F1', fields), finding('F2', { ...fields, same_as: true }), finding('F3', fields)]
    const rt = runtime(reviewResponder({ C1: { status: 'covered', findings } }))
    const out = await rt.run('review-pipeline', reviewArgs())
    const batch = rt.calls.find((c) => c.opts.label === `verify C1 ${kind} x2`)
    assert.ok(batch, `one ${kind} batch for the cell`)
    assert.deepEqual(idsOf(batch.prompt), ['F1', 'F3'])
    assert.deepEqual(labels(rt.calls, 'verify F'), ['verify F2'])
    assert.equal(out.verified, 3)
  }
})

const reproduceArgs = (units) => ({
  mode: 'reproduce',
  run_dir: '/runs/apply',
  store: { slug: 'demo' },
  flow: 'demo',
  milestone: 'D',
  round: 1,
  units,
})

const reproduceResponder = () => (prompt, opts) => {
  const ids = idsOf(prompt)
  if (opts.agentType === 'review-verifier') {
    return { task: lineOf(prompt, 'task'), reproductions: ids.map((f) => ({ finding: f, verdict: 'gone' })) }
  }
  throw new Error(`no canned return for ${opts.agentType}`)
}

test('review-pipeline reproduce: every unit goes to a verifier, whatever route it carries', async () => {
  const rt = runtime(reproduceResponder())
  const out = await rt.run('review-pipeline', reproduceArgs([
    { task: 'fix-a', files: ['a.rs'], findings: ['F1', 'F2'], route: 'checker' },
    { task: 'fix-b', files: ['b.rs'], findings: ['F3'], route: 'verifier' },
    { task: 'fix-c', files: ['c.rs'], findings: ['F4'] },
  ]))
  assert.deepEqual(rt.calls.map((c) => c.opts.agentType), ['review-verifier', 'review-verifier', 'review-verifier'])
  assert.deepEqual(labels(rt.calls, 'reproduce fix').sort(), ['reproduce fix-a', 'reproduce fix-b', 'reproduce fix-c'])
  assert.equal(out.agents, 3)
  assert.deepEqual(out.units.map((u) => [u.task, u.status]), [['fix-a', 'ok'], ['fix-b', 'ok'], ['fix-c', 'ok']])
  assert.deepEqual(out.units[1].reproductions, [{ finding: 'F3', verdict: 'gone' }])
  assert.deepEqual(out.errors, [])
})

test('review-pipeline: a wave given both a slug and a scope is refused, as is any store but one slug or scope, in both modes', async () => {
  const units = [{ task: 'fix-a', files: ['a.rs'], findings: ['F1'] }]
  const cases = [
    [{ slug: 'demo', scope: 'sweep' }, 'store must hold exactly one of slug or scope'],
    [{}, 'store must hold exactly one of slug or scope'],
    [undefined, 'store must hold exactly one of slug or scope'],
    [{ scope: 'sweep; rm x' }, 'store.scope does not match '],
    [{ slug: 'Demo' }, 'store.slug does not match '],
  ]
  for (const [store, problem] of cases) {
    for (const args of [reviewArgs({ store }), { ...reproduceArgs(units), store }]) {
      const rt = runtime(() => { throw new Error('no agent should start') })
      const out = await rt.run('review-pipeline', args)
      const what = `${args.mode || 'wave'} ${JSON.stringify(store)}`
      assert.deepEqual(rt.calls, [], what)
      assert.ok(out.errors.some((e) => e.startsWith(problem)), `${what}: ${JSON.stringify(out.errors)}`)
      assert.ok(out.errors.at(-1).endsWith('no agent launched'), what)
    }
  }
})

test('review-pipeline: a scope store reaches the prompts of both modes', async () => {
  const store = { scope: 'sweep' }
  const wave = runtime(reviewResponder({}))
  assert.deepEqual((await wave.run('review-pipeline', reviewArgs({ store }))).errors, [])
  const repro = runtime(reproduceResponder())
  const units = [{ task: 'fix-a', files: ['a.rs'], findings: ['F1'] }]
  assert.deepEqual((await repro.run('review-pipeline', { ...reproduceArgs(units), store })).errors, [])
  for (const { calls } of [wave, repro]) {
    assert.equal(lineOf(calls[0].prompt, 'store'), '--scope sweep')
    assert.equal(lineOf(calls[0].prompt, 'ledger') || null, null)
  }
})

test('review-pipeline reproduce: a slug store opens every prompt with its ledger line', async () => {
  const rt = runtime(reproduceResponder())
  await rt.run('review-pipeline', reproduceArgs([
    { task: 'fix-a', files: ['a.rs'], findings: ['F1'] },
    { task: 'fix-b', files: ['b.rs'], findings: ['F2'] },
  ]))
  assert.equal(rt.calls.length, 2)
  for (const { prompt } of rt.calls) assert.equal(prompt.split('\n')[0], LEDGER)
})

test('review-pipeline reproduce: a milestone id with an underscore is refused before any agent starts', async () => {
  const rt = runtime(() => { throw new Error('no agent should start') })
  const units = [{ task: 'fix-a', files: ['a.rs'], findings: ['F1'] }]
  const out = await rt.run('review-pipeline', { ...reproduceArgs(units), milestone: 'fix_1' })
  assert.deepEqual(rt.calls, [])
  assert.ok(out.errors.some((e) => e.startsWith('milestone "fix_1" does not match ')), JSON.stringify(out.errors))
})

test('review-pipeline: a verifier prompt names who records the verdict and what to return', async () => {
  const findings = [finding('F1'), finding('F2', { route: 'panel' }), finding('F3', { severity: 'minor' }), finding('F4', { severity: 'minor' })]
  const rt = runtime(reviewResponder({ C1: { status: 'covered', findings } }))
  await rt.run('review-pipeline', reviewArgs())
  const askOf = (label) => rt.calls.find((c) => c.opts.label === label).prompt.split('\n').at(-1)
  assert.match(askOf('verify F1'), /review show F1 --for verifier --slug demo`.*`--by verifier`\. Return the verdict-return object\.$/)
  assert.match(askOf('panel F2 seat 2'), /`--by panel --seat 2`\. Return the verdict-return object\.$/)
  assert.match(askOf('verify C1 minor x2'), /review show F3,F4 .*`--by verifier`\. Return one verdict-return object per finding under `verdicts`\.$/)
})

test('review-pipeline: a dead cell agent fills a no-return row and a thrown one an error row', async () => {
  const rt = runtime(reviewResponder({ C1: null, C2: new Error('boom') }))
  const out = await rt.run('review-pipeline', reviewArgs({
    cells: [{ id: 'C1', agentType: 'review-finder' }, { id: 'C2', agentType: 'review-sweeper' }],
  }))
  assert.deepEqual(out.cells, [
    { id: 'C1', status: 'no-return', findings: 0 },
    { id: 'C2', status: 'error', findings: 0 },
  ])
  assert.ok(out.errors.some((e) => e.startsWith('cell C1: agent returned nothing')))
  assert.ok(out.errors.some((e) => e.startsWith('cell C2: boom')))

  const repro = runtime(() => null)
  const unit = await repro.run('review-pipeline', reproduceArgs([{ task: 'fix-a', files: [], findings: ['F1'] }]))
  assert.equal(unit.units[0].status, 'no-return')
  assert.ok(unit.errors.some((e) => e.includes('F1 unchecked')))
})

test('review-pipeline: a thrown checker still returns the index and names its ids', async () => {
  const findings = ['F1', 'F2'].map((id) => finding(id, { route: 'checker', kind: 'cleanup' }))
  const rt = runtime(reviewResponder(
    { C1: { status: 'covered', findings } },
    { checker: () => { throw new Error('boom') } },
  ))
  const out = await rt.run('review-pipeline', reviewArgs())
  assert.deepEqual(out.cells, [{ id: 'C1', status: 'covered', findings: 2, escalated: 0 }])
  assert.equal(out.verified, 0)
  assert.deepEqual(out.errors, ['check batch 1: boom; F1, F2 left unverified'])
})

test('review-pipeline: a thrown verifier names what it left unverified', async () => {
  const findings = [
    finding('F1'),
    finding('F2', { route: 'panel' }),
    finding('F3', { severity: 'minor' }),
    finding('F4', { severity: 'minor' }),
  ]
  const rt = runtime(reviewResponder(
    { C1: { status: 'covered', findings } },
    { verifier: () => { throw new Error('boom') } },
  ))
  const out = await rt.run('review-pipeline', reviewArgs())
  assert.equal(out.cells[0].status, 'covered')
  assert.deepEqual(out.errors.toSorted(), [
    'panel F2 seat 1: boom; F2 left unverified',
    'panel F2 seat 2: boom; F2 left unverified',
    'panel F2 seat 3: boom; F2 left unverified',
    'verify C1 minor batch: boom; F3, F4 left unverified',
    'verify F1: boom; F1 left unverified',
  ])
})

const LEDGER = 'ledger: .claude/flows/demo/review.toml'
const planArgs = (extra) => ({
  slug: 'demo',
  run: 'U1',
  mode: 'full',
  depth: 'standard',
  run_dir: '/runs/U1',
  ledger_line: LEDGER,
  schemas: SCHEMAS,
  ...extra,
})
const recheckArgs = (extra) => planArgs({ mode: 'recheck', depth: 'quick', targets: ['D3'], ...extra })
const milestonePlanArgs = (extra) => recheckArgs({ mode: 'milestone', ...extra })

// The lead composes one review-finder cell and settles with the test's return;
// everything else falls through to the review responder.
const planResponder = ({ survey, baselines, settle: settleRet, verifier } = {}) => {
  const review = reviewResponder({}, { verifier })
  return (prompt, opts) => {
    if (opts.agentType === 'review-surveyor') return survey
    if (opts.agentType === 'verification') return baselines(prompt)
    if (opts.agentType === 'plan-review-lead') {
      if (opts.label.startsWith('lead compose')) return { wave: 1, cells: [{ id: 'C1', agentType: 'review-finder' }] }
      if (opts.label.startsWith('lead settle')) return settleRet || { next: null, unverified: [] }
      if (opts.label === 'lead audit') return { sampled: 2, overturned: [], contested: [] }
    }
    return review(prompt, opts)
  }
}

test('plan-review: baseline keys match, an unknown key is an error and a none line passes through', async () => {
  const rt = runtime(planResponder({
    survey: {
      digest: 'profile: plan',
      verification: [
        { key: 'tests', command: 'cargo test' },
        { key: 'build', command: 'cargo build' },
        { key: 'lint', command: 'none — no linter configured' },
      ],
    },
    baselines: () => ({
      baselines: [
        { key: 'tests', outcome: 'pass', log: '/logs/tests.log' },
        { key: 'bogus', outcome: 'pass', log: '/logs/bogus.log' },
      ],
    }),
  }))
  const out = await rt.run('plan-review', planArgs())
  const verification = rt.calls.find((c) => c.opts.agentType === 'verification')
  assert.match(verification.prompt, /^- cargo test$/m)
  assert.doesNotMatch(verification.prompt, /no linter/)
  const compose = rt.calls.find((c) => c.opts.label.startsWith('lead compose')).prompt
  assert.match(compose, /^ {2}tests: \/logs\/tests\.log$/m)
  assert.match(compose, /^ {2}build: none — the verification agent returned no log$/m)
  assert.match(compose, /^ {2}lint: none — no linter configured$/m)
  assert.ok(out.errors.some((e) => e.includes('unknown or repeated key "bogus"')))
  assert.ok(out.errors.some((e) => e.startsWith('baseline build: verification returned no log')))
})

test('plan-review: the agent total adds the child pipeline\'s agents', async () => {
  const plan = planResponder({
    survey: { digest: 'profile: plan', verification: [{ key: 'tests', command: 'cargo test' }] },
    baselines: () => ({ baselines: [{ key: 'tests', outcome: 'pass', log: '/logs/tests.log' }] }),
  })
  // The child's cell returns one major defect, so the wave costs a cell and a verifier.
  const rt = runtime((prompt, opts) => (opts.label === 'cell C1 review-finder'
    ? { status: 'covered', findings: [finding('F1')] }
    : plan(prompt, opts)))
  const out = await rt.run('plan-review', planArgs())
  assert.equal(out.waves.length, 1)
  assert.equal(out.waves[0].agents, 2)
  // surveyor, verification, compose, settle and audit, plus the wave's two
  assert.equal(out.agents, 7)
  assert.equal(rt.calls.length, out.agents)
  assert.deepEqual(out.audit, { sampled: 2, overturned: [], contested: [] })
  assert.deepEqual(out.errors, [])
})

test('plan-review: a milestone run surveys, hands the lead its targets and allows only the escalation probe as a follow-up', async () => {
  const targets = ['milestone:B.goal', 'task:add-guard.spec.accept']
  const survey = { digest: 'profile: plan', verification: [{ key: 'tests', command: 'cargo test' }] }
  const baselines = () => ({ baselines: [{ key: 'tests', outcome: 'pass', log: '/logs/tests.log' }] })
  const runWith = async (cells) => {
    const plan = planResponder({ survey, baselines })
    const rt = runtime((prompt, opts) => (opts.label === 'lead settle wave 1'
      ? { next: { wave: 2, cells }, unverified: [] }
      : plan(prompt, opts)))
    const out = await rt.run('plan-review', milestonePlanArgs({ targets }))
    return { rt, out }
  }

  const { rt, out } = await runWith([{ id: 'C2', agentType: 'review-finder' }])
  const compose = rt.calls.find((c) => c.opts.label.startsWith('lead compose')).prompt
  assert.equal(lineOf(compose, 'mode'), 'milestone')
  assert.match(compose, /^targets:\n {2}milestone:B\.goal\n {2}task:add-guard\.spec\.accept$/m)
  assert.match(compose, /^ {2}tests: \/logs\/tests\.log$/m)
  assert.match(compose, /^survey:\n {2}profile: plan$/m)
  assert.equal(labels(rt.calls, 'surveyor').length, 1)
  assert.deepEqual(out.waves.map((w) => w.wave), [1, 2])
  assert.equal(out.mode, 'milestone')
  assert.deepEqual(out.errors, [])

  const wide = await runWith([{ id: 'C2', agentType: 'review-finder' }, { id: 'C3', agentType: 'review-finder' }])
  assert.deepEqual(wide.out.waves.map((w) => w.wave), [1])
  assert.ok(wide.out.errors.some((e) => e.includes('in milestone mode, which allows only one')), JSON.stringify(wide.out.errors))
})

test('plan-review: a milestone run with no targets or another depth is refused before any agent starts', async () => {
  const cases = [
    [{ targets: undefined }, 'targets must be a non-empty array of one-line targets in milestone mode'],
    [{ targets: [] }, 'targets must be a non-empty array of one-line targets in milestone mode'],
    [{ depth: 'standard' }, 'milestone mode runs at depth quick'],
  ]
  for (const [extra, problem] of cases) {
    const rt = runtime(() => { throw new Error('no agent should start') })
    const out = await rt.run('plan-review', milestonePlanArgs(extra))
    assert.deepEqual(rt.calls, [])
    assert.deepEqual(out.errors, [problem, 'no agent launched'])
  }
})

test('plan-review: escalations is empty by default and collects a lead escalate, capped', async () => {
  const quiet = runtime(planResponder())
  const plain = await quiet.run('plan-review', recheckArgs())
  assert.deepEqual(plain.escalations, [])
  assert.equal(Object.keys(plain).at(-1), 'escalations')

  const rt = runtime(planResponder({ settle: { next: null, unverified: [], escalate: `  ${'y'.repeat(2500)}  ` } }))
  const out = await rt.run('plan-review', recheckArgs())
  assert.deepEqual(out.escalations, [{ from: 'lead settle wave 1', text: cutText('y') }])
  assert.deepEqual(out.errors, [])
})

test('plan-review: a refused launch still carries escalations', async () => {
  const rt = runtime(() => { throw new Error('no agent should start') })
  const out = await rt.run('plan-review', planArgs({ slug: 'Bad Slug' }))
  assert.deepEqual(rt.calls, [])
  assert.deepEqual(out.escalations, [])
  assert.equal(out.errors.at(-1), 'no agent launched')
})

test('plan-investigate: an escalate is trimmed and capped, a blank one dropped, and escalations sits last', async () => {
  const escalates = { a: 'q'.repeat(2500), b: '   ' }
  const rt = runtime((prompt) => {
    const id = lineOf(prompt, 'lens')
    const ret = { id, verdict: 'answered', note: lineOf(prompt, 'note') }
    return id in escalates ? { ...ret, escalate: escalates[id] } : ret
  })
  const lens = (id) => ({ id, question: `what does ${id} need?` })
  const out = await rt.run('plan-investigate', { slug: 'demo', lenses: [lens('a'), lens('b'), lens('c')] })
  assert.deepEqual(out.escalations, [{ lens: 'a', text: cutText('q') }])
  assert.equal(Object.keys(out).at(-1), 'escalations')
  assert.deepEqual(out.notes.map((n) => n.status), ['ok', 'ok', 'ok'])
  assert.deepEqual(out.errors, [])
})

test('plan-prove: an escalate is trimmed and capped, a blank one dropped, and escalations sits last', async () => {
  const escalates = { A: 'q'.repeat(2500), B: '   ' }
  const rt = runtime((prompt, opts) => {
    const id = opts.label.split(' ')[1]
    const ret = { unactionable: 0, false_premises: 0, note: lineOf(prompt, 'note') }
    return id in escalates ? { ...ret, escalate: escalates[id] } : ret
  })
  const milestones = [{ id: 'A', tasks: [1] }, { id: 'B', tasks: [2] }, { id: 'C', tasks: [3] }]
  const out = await rt.run('plan-prove', { slug: 'demo', milestones })
  assert.deepEqual(out.escalations, [{ milestone: 'A', text: cutText('q') }])
  assert.equal(Object.keys(out).at(-1), 'escalations')
  assert.deepEqual(out.reads.map((r) => r.status), ['ok', 'ok', 'ok'])
  assert.deepEqual(out.errors, [])
})

test('plan-review: reverify skips an id the lead already returned unverified', async () => {
  const rt = runtime(planResponder({ settle: { next: null, unverified: ['F2'], reverify: ['F2', 'F3'] } }))
  const out = await rt.run('plan-review', recheckArgs())
  const again = rt.calls.filter((c) => c.opts.label.startsWith('reverify'))
  assert.equal(again.length, 1)
  assert.deepEqual(idsOf(again[0].prompt), ['F3'])
  assert.deepEqual(out.unverified, ['F2'])
  assert.deepEqual(out.errors, [])
})

test('plan-review: a reverify_single id gets its own dispatch while the rest share one batch', async () => {
  const rt = runtime(planResponder({ settle: { next: null, unverified: [], reverify: ['F1', 'F3', 'F4'], reverify_single: ['F1'] } }))
  const out = await rt.run('plan-review', recheckArgs())
  const again = rt.calls.filter((c) => c.opts.label.startsWith('reverify'))
  assert.deepEqual(again.map((c) => c.opts.label).sort(), ['reverify F1', 'reverify x2'])
  const single = again.find((c) => c.opts.label === 'reverify F1')
  assert.deepEqual(idsOf(single.prompt), ['F1'])
  assert.doesNotMatch(single.prompt, /^batch: /m)
  const batch = again.find((c) => c.opts.label === 'reverify x2')
  assert.deepEqual(idsOf(batch.prompt), ['F3', 'F4'])
  assert.match(batch.prompt, /^batch: reverify-1$/m)
  assert.match(batch.prompt, /Return one verdict-return object per finding under `verdicts`\.$/m)
  assert.match(single.prompt, /Return the verdict-return object\.$/m)
  assert.deepEqual(out.unverified, [])
  assert.deepEqual(out.errors, [])
})

test('plan-review: an id the reverify batch omits counts as unverified', async () => {
  const rt = runtime(planResponder({
    settle: { next: null, unverified: [], reverify: ['F3', 'F4'] },
    verifier: (ids, prompt) => (/^batch: /m.test(prompt) ? { verdicts: [confirmed('F3')] } : confirmed(ids[0])),
  }))
  const out = await rt.run('plan-review', recheckArgs())
  assert.deepEqual(out.unverified, ['F4'])
  assert.ok(out.errors.some((e) => e.startsWith('reverify batch: no verdict returned for F4')))
})

const milestoneArgs = (tasks, extra) => ({ slug: 'demo', milestone: 'D', root: '/repo', tasks, ...extra })
const task = (id, files, fields) => ({ id, executor: 'lite', needs: [], files, conflicts: [], ...fields })
const workerReturn = (id, status = 'done', extra) => ({
  task: id,
  status,
  note: `docs/flows/demo/notes/run/task-${id}.md`,
  files_touched: [],
  deviations: [],
  handover: '',
  ...extra,
})

// Lets every queued microtask and the pool's Promise.race run to quiescence.
const tick = () => new Promise((resolve) => setImmediate(resolve))
const taskOf = (call) => Number(call.opts.label.match(/^task (\d+) /)[1])
const started = (rt) => rt.calls.map(taskOf)
const inFlight = (rt) => rt.calls.filter((c) => !c.settled).map(taskOf)
const finish = async (rt, id, status = 'done', extra) => {
  const call = rt.calls.find((c) => taskOf(c) === id && !c.settled)
  assert.ok(call, `task ${id} is in flight`)
  call.resolve(workerReturn(id, status, extra))
  await tick()
}

test('implement-milestone: a short task starts while a long file-disjoint task is in flight', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['long.rs']),
    task(2, ['short.rs']),
    task(3, ['next.rs'], { needs: [2] }),
  ]))
  await tick()
  assert.deepEqual(started(rt), [1, 2])
  await finish(rt, 2)
  assert.deepEqual(inFlight(rt).sort(), [1, 3])
  await finish(rt, 3)
  await finish(rt, 1)
  const out = await done
  assert.deepEqual(out.tasks.map((t) => [t.id, t.status]), [[1, 'done'], [2, 'done'], [3, 'done']])
})

test('implement-milestone: an after task starts once its target is done', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs'], { after: [1] })]))
  await tick()
  assert.deepEqual(started(rt), [1])
  await finish(rt, 1)
  assert.deepEqual(inFlight(rt), [2])
  assert.match(rt.calls[1].prompt, /^after-premises: /m)
  await finish(rt, 2)
  const out = await done
  assert.deepEqual(out.tasks.map((t) => t.status), ['done', 'done'])
})

test('implement-milestone: each worker prompt names its own agent', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs'], { executor: 'deep' })]))
  await tick()
  assert.deepEqual(rt.calls.map((c) => lineOf(c.prompt, 'agent')), ['plan-worker-lite', 'plan-worker-deep'])
  await finish(rt, 1)
  await finish(rt, 2)
  await done
})

test('implement-milestone: an after task is blocked when its target fails', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs'], { after: [1] })]))
  await tick()
  await finish(rt, 1, 'failed')
  const out = await done
  assert.deepEqual(started(rt), [1])
  assert.deepEqual(out.tasks.map((t) => [t.id, t.status]), [[1, 'failed'], [2, 'blocked']])
})

test('conflicts: two tasks naming each other are never in flight together', async () => {
  const rt = runtime(null, { deferred: true })
  // Every task holds its own file, so only `conflicts` can keep 2 and 3 apart.
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['c.rs']),
    task(2, ['a.rs'], { conflicts: [3] }),
    task(3, ['b.rs'], { conflicts: [2] }),
  ]))
  await tick()
  assert.deepEqual(started(rt), [1, 2])
  await finish(rt, 1)
  assert.deepEqual(inFlight(rt), [2])
  await finish(rt, 2)
  assert.deepEqual(inFlight(rt), [3])
  await finish(rt, 3)
  const out = await done
  assert.deepEqual(out.tasks.map((t) => t.status), ['done', 'done', 'done'])
})

test('conflicts: a task waits until every running task that names it has returned', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.rs'], { conflicts: [3] }),
    task(2, ['b.rs'], { conflicts: [3] }),
    task(3, ['c.rs'], { conflicts: [1, 2] }),
  ]))
  await tick()
  assert.deepEqual(started(rt), [1, 2])
  await finish(rt, 1)
  assert.deepEqual(inFlight(rt), [2])
  await finish(rt, 2)
  assert.deepEqual(inFlight(rt), [3])
  await finish(rt, 3)
  await done
})

test('conflicts: two tasks with empty lists run together whatever their files', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['a.rs'])]))
  await tick()
  assert.deepEqual(inFlight(rt), [1, 2])
  await finish(rt, 1)
  await finish(rt, 2)
  await done
})

const siblingsOf = async (tasks) => {
  const rt = runtime((prompt) => workerReturn(Number(lineOf(prompt, 'task'))))
  await rt.run('implement-milestone', milestoneArgs(tasks))
  return new Map(rt.calls.map((c) => [taskOf(c), lineOf(c.prompt, 'siblings')]))
}

test('siblings: a task that waits on this one, directly or through others, is left out', async () => {
  const lines = await siblingsOf([
    task(1, ['a.rs']),
    task(2, ['b.rs'], { needs: [1] }),
    task(3, ['c.rs'], { after: [2] }),
    task(4, ['d.rs']),
  ])
  assert.equal(lines.get(1), 'd.rs')
})

test('siblings: a task named in conflicts is left out, and any other pending task is kept', async () => {
  const lines = await siblingsOf([
    task(1, ['a.rs'], { conflicts: [2] }),
    task(2, ['b.rs'], { conflicts: [1] }),
    task(3, ['c.rs'], { needs: [4] }),
    task(4, ['d.rs']),
  ])
  assert.equal(lines.get(1), 'c.rs, d.rs')
})

test('siblings: a task never holds its own files, whatever their case, slashes or folder', async () => {
  const lines = await siblingsOf([
    task(1, ['Src/A.rs', 'docs/']),
    task(2, ['src\\a.rs', 'Docs/x.md', 'docs', 'docs-old/y.md']),
  ])
  assert.equal(lines.get(1), 'docs-old/y.md')
})

test('siblings: a task started beside a running one is told its files', async () => {
  const lines = await siblingsOf([task(1, ['a.rs']), task(2, ['b.rs'])])
  assert.equal(lines.get(1), 'b.rs')
  assert.equal(lines.get(2), 'a.rs')
})

test('conflicts: a launch whose tasks carry no conflicts key is refused, naming the install command', async () => {
  const rt = runtime(() => { throw new Error('no agent should start') })
  const out = await rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.rs'], { conflicts: undefined }),
    task(2, ['b.rs'], { conflicts: undefined }),
  ]))
  assert.deepEqual(rt.calls, [])
  assert.deepEqual(out.tasks, [])
  assert.equal(out.errors.length, 2)
  assert.match(out.errors[0], /^no conflicts key on task 1, task 2: .*`cargo xtask install tomlctl`/)
  assert.equal(out.errors.at(-1), 'no agent launched')
})

test('conflicts: a malformed list refuses the launch', async () => {
  for (const bad of ['2', null, [9], ['2']]) {
    const rt = runtime(() => { throw new Error('no agent should start') })
    const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'], { conflicts: bad }), task(2, ['b.rs'])]))
    assert.deepEqual(rt.calls, [], `conflicts ${JSON.stringify(bad)}`)
    assert.ok(out.errors.some((e) => e.startsWith('task 1: conflicts ')), `conflicts ${JSON.stringify(bad)}`)
  }
})

test('implement-milestone: needs_files reaches the index', async () => {
  const rt = runtime((prompt, opts) => {
    const id = Number(opts.label.match(/^task (\d+) /)[1])
    return id === 1 ? workerReturn(1, 'failed', { needs_files: ['other.rs'] }) : workerReturn(id)
  })
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs'])]))
  assert.equal(out.tasks[0].status, 'failed')
  assert.deepEqual(out.tasks[0].needs_files, ['other.rs'])
  assert.deepEqual(out.tasks[1].needs_files, [])
  assert.equal(out.tasks[0].error, null)
  assert.deepEqual(out.errors, [])
  assert.deepEqual(rt.phases, ['implement D', 'Run'])
})

test('implement-milestone: a malformed needs_files is dropped and reported, the status kept', async () => {
  const cases = [
    [['../outside.rs'], 'failed'],
    [['src/../../etc/passwd'], 'failed'],
    [['/abs/path.rs'], 'failed'],
    [['C:\\abs\\path.rs'], 'failed'],
    [['two\nlines.rs'], 'failed'],
    [[''], 'failed'],
    [['https://a/b'], 'failed'],
    [['.'], 'failed'],
    [['./'], 'failed'],
    [Array.from({ length: 17 }, (_, i) => `f${i}.rs`), 'failed'],
    [['other.rs'], 'done'],
  ]
  for (const [needs, status] of cases) {
    const rt = runtime(() => workerReturn(1, status, { needs_files: needs }))
    const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])]))
    const what = `${status} ${JSON.stringify(needs).slice(0, 40)}`
    assert.equal(out.tasks[0].status, status, what)
    assert.deepEqual(out.tasks[0].needs_files, [], what)
    assert.match(out.tasks[0].error, /needs_files/, what)
    assert.equal(out.tasks[0].note, 'docs/flows/demo/notes/run/task-1.md', what)
    assert.ok(out.errors.some((e) => e.startsWith('task 1: worker ') && e.endsWith('needs_files dropped')), what)
  }
})

test('implement-milestone: a needs_files folder with a trailing slash passes', async () => {
  const needs = ['src/flow/', 'src//a.rs']
  const rt = runtime(() => workerReturn(1, 'failed', { needs_files: needs }))
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])]))
  assert.deepEqual(out.tasks[0].needs_files, needs)
  assert.equal(out.tasks[0].error, null)
})

test('implement-milestone: sixteen nested needs_files pass', async () => {
  const needs = Array.from({ length: 16 }, (_, i) => `src/m${i}/mod.rs`)
  const rt = runtime(() => workerReturn(1, 'failed', { needs_files: needs }))
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])]))
  assert.deepEqual(out.tasks[0].needs_files, needs)
  assert.equal(out.tasks[0].error, null)
})

test('implement-milestone: max_compile_parallel holds back crate tasks but not the rest', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['src/a.rs']),
    task(2, ['crate/Cargo.toml']),
    task(3, ['claude/skills/x.md']),
    task(4, ['src/b.rs', 'docs/b.md']),
  ], { max_compile_parallel: 1 }))
  await tick()
  assert.deepEqual(started(rt), [1, 3])
  await finish(rt, 3)
  assert.deepEqual(inFlight(rt), [1])
  await finish(rt, 1)
  assert.deepEqual(inFlight(rt), [2])
  await finish(rt, 2)
  assert.deepEqual(inFlight(rt), [4])
  await finish(rt, 4)
  const out = await done
  assert.deepEqual(out.tasks.map((t) => t.status), ['done', 'done', 'done', 'done'])
  assert.deepEqual(out.errors, [])
})

test('implement-milestone: without max_compile_parallel, every ready file-disjoint task starts at once', async () => {
  const ids = Array.from({ length: 12 }, (_, i) => i + 1)
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    ...ids.map((id) => task(id, [`src/m${id}.rs`], id === 1 ? { conflicts: [13] } : {})),
    task(13, ['src/m1.rs'], { conflicts: [1] }),
  ]))
  await tick()
  assert.deepEqual(started(rt), ids)
  await finish(rt, 1)
  assert.deepEqual(started(rt), [...ids, 13])
  for (const id of [...ids.slice(1), 13]) await finish(rt, id)
  const out = await done
  assert.ok(out.tasks.every((t) => t.status === 'done'))
})

test('implement-milestone: two builds tasks run together beside other tasks, and a third waits for the default cap', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.md'], { builds: false }),
    task(2, ['b.md'], { builds: true }),
    task(3, ['c.md'], { builds: true }),
    task(4, ['d.md'], { builds: true }),
    task(5, ['e.md'], { builds: false }),
  ]))
  await tick()
  assert.deepEqual(started(rt), [1, 2, 3, 5])
  await finish(rt, 1)
  assert.deepEqual(inFlight(rt).sort(), [2, 3, 5])
  await finish(rt, 2)
  assert.deepEqual(inFlight(rt).sort(), [3, 4, 5])
  await finish(rt, 3)
  await finish(rt, 4)
  await finish(rt, 5)
  const out = await done
  assert.deepEqual(out.tasks.map((t) => t.status), ['done', 'done', 'done', 'done', 'done'])
  assert.deepEqual(out.errors, [])
})

test('implement-milestone: max_build_parallel caps builds tasks and leaves the rest alone', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.md'], { builds: true }),
    task(2, ['b.md'], { builds: true }),
    task(3, ['c.md']),
  ], { max_build_parallel: 1 }))
  await tick()
  assert.deepEqual(started(rt), [1, 3])
  await finish(rt, 3)
  assert.deepEqual(inFlight(rt), [1])
  await finish(rt, 1)
  assert.deepEqual(inFlight(rt), [2])
  await finish(rt, 2)
  const out = await done
  assert.deepEqual(out.tasks.map((t) => t.status), ['done', 'done', 'done'])
})

test('implement-milestone: a malformed max_build_parallel refuses the launch', async () => {
  for (const bad of [0, -1, 1.5, '2', null]) {
    const rt = runtime(() => { throw new Error('no agent should start') })
    const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])], { max_build_parallel: bad }))
    assert.deepEqual(rt.calls, [], `max_build_parallel ${JSON.stringify(bad)}`)
    assert.ok(out.errors.some((e) => e.startsWith('max_build_parallel ')), `max_build_parallel ${JSON.stringify(bad)}`)
    assert.equal(out.errors.at(-1), 'no agent launched')
  }
})

test('implement-milestone: a drain return stops new starts, lets the tasks in flight finish and reports the rest held', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.md'], { conflicts: [3] }),
    task(2, ['b.md']),
    task(3, ['a.md'], { conflicts: [1] }),
    task(4, ['d.md'], { needs: [1] }),
  ]))
  await tick()
  assert.deepEqual(started(rt), [1, 2])
  await finish(rt, 1, 'done', { drain: true })
  // Tasks 3 and 4 could start now, but nothing new does.
  assert.deepEqual(started(rt), [1, 2])
  assert.deepEqual(inFlight(rt), [2])
  await finish(rt, 2)
  const out = await done
  assert.deepEqual(started(rt), [1, 2])
  assert.deepEqual(out.tasks.map((t) => [t.id, t.status]), [[1, 'done'], [2, 'done'], [3, 'held'], [4, 'held']])
  assert.equal(out.drained, true)
  assert.deepEqual(out.errors, [])
  assert.deepEqual(Object.keys(out), ['slug', 'milestone', 'tasks', 'errors', 'script_version', 'drained', 'escalations'])
})

test('implement-milestone: drained is absent when no worker returned drain', async () => {
  const rt = runtime((prompt, opts) => workerReturn(taskOf({ opts }), 'done', { drain: false }))
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])]))
  assert.equal('drained' in out, false)
  assert.deepEqual(out.tasks.map((t) => t.status), ['done'])
})

test('implement-milestone: a non-boolean builds refuses the launch', async () => {
  for (const bad of ['true', 1, null]) {
    const rt = runtime(() => { throw new Error('no agent should start') })
    const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'], { builds: bad })]))
    assert.deepEqual(rt.calls, [], `builds ${JSON.stringify(bad)}`)
    assert.ok(out.errors.some((e) => e.startsWith('task 1: builds ')), `builds ${JSON.stringify(bad)}`)
    assert.equal(out.errors.at(-1), 'no agent launched')
  }
})

test('implement-milestone: escalations is empty by default and sits last', async () => {
  const rt = runtime((prompt, opts) => workerReturn(taskOf({ opts })))
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])]))
  assert.deepEqual(out.escalations, [])
  assert.deepEqual(Object.keys(out), ['slug', 'milestone', 'tasks', 'errors', 'script_version', 'escalations'])

  const refused = await runtime(() => null).run('implement-milestone', milestoneArgs([]))
  assert.deepEqual(refused.escalations, [])
})

test('implement-milestone: an escalate string surfaces capped at 2000 characters', async () => {
  const rt = runtime((prompt, opts) => {
    const id = taskOf({ opts })
    if (id === 1) return workerReturn(1, 'done', { escalate: 'z'.repeat(2500) })
    if (id === 2) return workerReturn(2, 'parked', { escalate: ' short ' })
    return workerReturn(id, 'done', { escalate: '   ' })
  })
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs']), task(3, ['c.rs'])]))
  assert.deepEqual(out.escalations, [{ task: 1, text: cutText('z') }, { task: 2, text: 'short' }])
  assert.deepEqual(out.tasks.map((t) => t.status), ['done', 'parked', 'done'])
  assert.deepEqual(out.errors, [])
})

test('implement-milestone: a thrown agent type not found stops new starts and yields one index error', async () => {
  const rt = runtime(null, { deferred: true })
  const done = rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.rs'], { conflicts: [3] }),
    task(2, ['b.rs'], { executor: 'deep' }),
    task(3, ['a.rs'], { conflicts: [1] }),
    task(4, ['d.rs'], { needs: [3] }),
  ]))
  await tick()
  assert.deepEqual(started(rt), [1, 2])
  const missing = (id) => new Error(`agent type '${id === 1 ? 'plan-worker-lite' : 'plan-worker-deep'}' not found. Available agents: general-purpose`)
  rt.calls[0].reject(missing(1))
  await tick()
  // Task 3 could start once task 1 freed its file, but nothing new does.
  assert.deepEqual(started(rt), [1, 2])
  rt.calls[1].reject(missing(2))
  await tick()
  const out = await done
  assert.deepEqual(started(rt), [1, 2])
  assert.deepEqual(out.tasks.map((t) => [t.id, t.status]), [[1, 'error'], [2, 'error'], [3, 'blocked'], [4, 'blocked']])
  assert.equal(out.errors.length, 1)
  assert.match(out.errors[0], /^task 1: worker agent type not loaded: agent type 'plan-worker-lite' not found/)
  assert.deepEqual(out.escalations, [])
})

test('implement-milestone: another thrown error does not stop the pool', async () => {
  const rt = runtime((prompt, opts) => {
    const id = taskOf({ opts })
    if (id === 1) throw new Error('boom')
    return workerReturn(id)
  })
  const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs'])]))
  assert.deepEqual(out.tasks.map((t) => [t.id, t.status]), [[1, 'error'], [2, 'done']])
  assert.equal(out.errors.length, 1)
})

test('implement-milestone: a malformed max_compile_parallel refuses the launch', async () => {
  for (const bad of [0, -1, 1.5, '2', null]) {
    const rt = runtime(() => { throw new Error('no agent should start') })
    const out = await rt.run('implement-milestone', milestoneArgs([task(1, ['a.rs'])], { max_compile_parallel: bad }))
    assert.deepEqual(rt.calls, [], `max_compile_parallel ${JSON.stringify(bad)}`)
    assert.deepEqual(out.tasks, [])
    assert.ok(out.errors.some((e) => e.startsWith('max_compile_parallel ')), `max_compile_parallel ${JSON.stringify(bad)}`)
    assert.equal(out.errors.at(-1), 'no agent launched')
  }
})

test('a note path with spaces around it is taken, and a blank one counts as no note', async () => {
  const lenses = ['a', 'b'].map((id) => ({ id, question: 'who owns it?' }))
  const noted = (id, note) => (id === 'a' || id === 1 ? `  ${note}\n` : '  ')
  const investigate = await runtime((prompt) => {
    const id = lineOf(prompt, 'lens')
    return { id, verdict: 'answered', note: noted(id, lineOf(prompt, 'note')) }
  }).run('plan-investigate', { slug: 'demo', lenses })
  assert.deepEqual(investigate.notes.map((n) => [n.status, n.note]), [['ok', 'docs/flows/demo/notes/a.md'], ['no-note', null]])

  const prove = await runtime((prompt) => ({ unactionable: 0, false_premises: 0, note: ` ${lineOf(prompt, 'note')} ` }))
    .run('plan-prove', { slug: 'demo', milestones: [{ id: 'A', tasks: [1] }] })
  assert.deepEqual(prove.reads.map((r) => [r.status, r.note]), [['ok', 'docs/flows/demo/notes/cold-read-A.md']])

  const milestone = await runtime((prompt, opts) => {
    const id = taskOf({ opts })
    return workerReturn(id, 'done', { note: noted(id, lineOf(prompt, 'note')) })
  }).run('implement-milestone', milestoneArgs([task(1, ['a.rs']), task(2, ['b.rs'])]))
  assert.deepEqual(milestone.tasks.map((t) => [t.note, t.error]), [['docs/flows/demo/notes/run/task-1.md', null], [null, 'wrote no note']])
})

test('a path of spaces alone is refused', async () => {
  const cases = [
    ['implement-milestone', milestoneArgs([task(1, ['a.rs'])], { root: '  ' }), 'root '],
    ['implement-milestone', milestoneArgs([task(1, ['  '])]), 'task 1: file '],
    ['plan-review', planArgs({ run_dir: '  ' }), 'run_dir '],
    ['review-pipeline', reproduceArgs([{ task: 'fix-a', files: ['  '], findings: ['F1'] }]), 'units[0].files '],
  ]
  for (const [name, args, prefix] of cases) {
    const rt = runtime(() => { throw new Error('no agent should start') })
    const out = await rt.run(name, args)
    assert.deepEqual(rt.calls, [], prefix)
    assert.ok(out.errors.some((e) => e.startsWith(prefix)), `${prefix}: ${JSON.stringify(out.errors)}`)
    assert.equal(out.errors.at(-1), 'no agent launched', prefix)
  }
})

test('label: a task carries its title, cut to 60 characters, and its executor', async () => {
  const rt = runtime((prompt, opts) => workerReturn(taskOf({ opts })))
  await rt.run('implement-milestone', milestoneArgs([
    task(1, ['a.rs'], { title: 'Add  the\nowner store', executor: 'deep' }),
    task(2, ['b.rs'], { title: '𝛼'.repeat(61) }),
    task(3, ['c.rs'], { title: '𝛼'.repeat(60) }),
    task(4, ['d.rs']),
  ]))
  assert.deepEqual(rt.calls.map((c) => c.opts.label), [
    'task 1 · Add the owner store (deep)',
    `task 2 · ${'𝛼'.repeat(59)}… (lite)`,
    `task 3 · ${'𝛼'.repeat(60)} (lite)`,
    'task 4 (lite)',
  ])
})

test('label: a lens carries its question', async () => {
  const rt = runtime((prompt) => ({ id: lineOf(prompt, 'lens'), verdict: 'answered', note: lineOf(prompt, 'note') }))
  await rt.run('plan-investigate', { slug: 'demo', lenses: [{ id: 'owners', question: 'who owns the store?' }] })
  assert.deepEqual(rt.calls.map((c) => c.opts.label), ['lens owners · who owns the store?'])
  assert.deepEqual(rt.phases, ['plan investigate', 'Investigate'])
})

test('label: a cold-read milestone carries its task count', async () => {
  const rt = runtime((prompt) => ({ unactionable: 0, false_premises: 0, note: lineOf(prompt, 'note') }))
  await rt.run('plan-prove', { slug: 'demo', milestones: [{ id: 'A', tasks: [1, 2] }, { id: 'B', tasks: [3] }] })
  assert.deepEqual(rt.calls.map((c) => c.opts.label), ['milestone A · 2 tasks', 'milestone B · 1 task'])
  assert.deepEqual(rt.phases, ['plan cold read', 'Cold read'])
})

test('label: a verifier carries the summary its cell returned, and an id without one stands alone', async () => {
  const findings = [
    finding('F1', { summary: 'the cap is off by one' }),
    finding('F2', { route: 'panel', summary: 'a token leaks' }),
    finding('F3'),
    finding('F4', { route: 'checker', kind: 'cleanup', summary: 'a stale name' }),
  ]
  const rt = runtime(reviewResponder(
    { C1: { status: 'covered', findings } },
    { checker: (ids) => ({ verdicts: ids.map((f) => ({ finding: f, verdict: 'unsettled' })) }) },
  ))
  const out = await rt.run('review-pipeline', reviewArgs())
  assert.deepEqual(labels(rt.calls, 'verify ').sort(), ['verify F1 · the cap is off by one', 'verify F3', 'verify F4 · a stale name'])
  assert.deepEqual(labels(rt.calls, 'panel '), [1, 2, 3].map((seat) => `panel F2 seat ${seat} · a token leaks`))
  assert.equal('summaries' in out, false)
})

test('label: a plan review\'s reverify carries the summary its wave returned', async () => {
  const plan = planResponder({ settle: { next: null, unverified: [], reverify: ['F1', 'F9'], reverify_single: ['F1', 'F9'] } })
  const rt = runtime((prompt, opts) => (opts.label.startsWith('cell ')
    ? { status: 'covered', findings: [finding('F1', { summary: 'the task names no file' })] }
    : plan(prompt, opts)))
  await rt.run('plan-review', recheckArgs())
  assert.deepEqual(labels(rt.calls, 'reverify '), ['reverify F1 · the task names no file', 'reverify F9'])
})

test('label: a cell given a slice or lenses carries them, and one without keeps its agent type', async () => {
  const rt = runtime(reviewResponder({}))
  await rt.run('review-pipeline', reviewArgs({
    wave: 2,
    cells: [
      { id: 'C1', agentType: 'review-finder', lenses: ['correctness', 'type-design'] },
      { id: 'C2', agentType: 'review-sweeper' },
      { id: 'C3', agentType: 'review-finder', slice: 'src/plan/', lenses: ['correctness'] },
      { id: 'C4', agentType: 'review-finder', slice: 'src/review/ +2' },
    ],
  }))
  assert.deepEqual(rt.calls.map((c) => c.opts.label), [
    'cell C1 · correctness, type-design',
    'cell C2 review-sweeper',
    'cell C3 · src/plan/: correctness',
    'cell C4 · src/review/ +2',
  ])
  assert.deepEqual(rt.phases, ['review wave 2', 'Cells', 'Verify'])
})

test('label: a reproduce unit keeps its id alone under its own stage', async () => {
  const rt = runtime(reproduceResponder())
  await rt.run('review-pipeline', reproduceArgs([{ task: 'fix-a', files: ['a.rs'], findings: ['F1'] }]))
  assert.deepEqual(rt.calls.map((c) => c.opts.label), ['reproduce fix-a'])
  assert.deepEqual(rt.phases, ['reproduce D', 'Reproduce'])
})

test('label: a plan review names its baselines and hands the lead\'s lenses to the wave', async () => {
  const plan = planResponder({
    survey: { digest: 'profile: plan', verification: [{ key: 'tests', command: 'cargo test' }, { key: 'lint', command: 'cargo clippy' }] },
    baselines: () => ({ baselines: [] }),
  })
  const rt = runtime((prompt, opts) => (opts.label.startsWith('lead compose')
    ? { wave: 1, cells: [{ id: 'C1', agentType: 'review-finder', lenses: ['intent-fidelity'] }] }
    : plan(prompt, opts)))
  await rt.run('plan-review', planArgs())
  assert.deepEqual(labels(rt.calls, 'baselines '), ['baselines x2 · tests, lint'])
  assert.deepEqual(labels(rt.calls, 'cell '), ['cell C1 · intent-fidelity'])
  assert.equal(rt.phases[0], 'plan review')
  const cells = rt.calls.find((c) => c.opts.label.startsWith('lead compose')).opts.schema.properties.cells
  assert.deepEqual(cells.items.properties.lenses, { type: 'array', items: { type: 'string' } })
  assert.deepEqual(cells.items.properties.slice, { type: 'string' })
})

test('workflow stub throws on an unknown name', async () => {
  const rt = runtime(() => null)
  await assert.rejects(async () => rt.run('no-such-workflow', {}), /unknown workflow/)
})
