// Runs the saved Workflow script ui-directions.js under stubbed runtime globals.
//
// The rig plays the agents: builders by `built`, critics by `readable`, and the
// `verification` agent by a small model of `plan critique open` and `read` in the
// output shapes those verbs print for the flags the script passes.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './load.mjs'

const { source: SOURCE, script: DIRECTIONS } = load('ui-directions.js')

const ROOT = '/work/app'
const RUN = '.implement-runs/demo/ui/B'
const FLAGS = (surface, reading) => `--slug demo --milestone B --surface ${surface} --round directions --reading ${reading}`
const NOTE = (surface, reading) => `docs/flows/demo/notes/run/ui-B-${surface}-directions-${reading}.md`

const direction = (name, surface = 'library') => ({ name, idea: `built around the ${name}`, tree: `/scratch/${surface}/${name}` })
const surfaceOf = (id, ...names) => ({ id, directions: names.map((n) => direction(n, id)) })
const argsWith = (extra) => ({ slug: 'demo', milestone: 'B', root: ROOT, surfaces: [surfaceOf('library', 'shelf', 'desk')], ...extra })

const lineOf = (prompt, key) => prompt.match(new RegExp(`^${key}: (.*)$`, 'm'))?.[1]
const tick = () => new Promise((resolve) => { setImmediate(resolve) })

// `built(name, surface)` is a builder's return, and `onDisk` whether its folder then
// holds a capture. `readable(surface, reading, attempt)` says whether a critic's note
// can be read. `verify(verb, answer)` may replace what the verification agent returns.
const rig = ({
  built = () => ({ status: 'done', reason: '' }),
  onDisk = (name, ret) => ret?.status === 'done',
  readable = () => true,
  readings = 2,
  verify = (verb, answer) => answer,
} = {}) => {
  const calls = []
  const phases = []
  const folders = new Map()
  const notes = new Map()
  const attempts = new Map()
  let running = 0
  const most = { builders: 0 }

  const build = async (prompt) => {
    const [surface, name] = [lineOf(prompt, 'surface'), lineOf(prompt, 'direction')]
    running += 1
    most.builders = Math.max(most.builders, running)
    await tick()
    running -= 1
    const ret = built(name, surface)
    if (onDisk(name, ret)) folders.set(surface, [...(folders.get(surface) || []), name])
    if (ret instanceof Error) throw ret
    return ret
  }
  const criticise = (prompt) => {
    const flags = prompt.split('\n')[0]
    const [, surface, reading] = flags.match(/--surface (\S+) .*--reading (\d)$/)
    const attempt = (attempts.get(flags) || 0) + 1
    attempts.set(flags, attempt)
    const answer = readable(surface, Number(reading), attempt)
    if (answer === null) return null
    if (answer) notes.set(flags, true)
    return { note: NOTE(surface, reading) }
  }
  const command = (line) => {
    const surface = line.match(/--surface (\S+)/)[1]
    const all = Array.from({ length: readings }, (_, i) => i + 1)
    if (line.includes('critique open')) return { surface, outcome: 'pass', output: `${all.map((k) => FLAGS(surface, k)).join('\n')}\n` }
    const unread = all.filter((k) => !notes.has(FLAGS(surface, k)))
    const isSaved = !unread.length || (line.includes(' --partial') && unread.length < readings)
    const said = isSaved
      ? { 'unread.*.reading': unread, 'candidates.*.name': [...(folders.get(surface) || []), 'today'].sort() }
      : { next: 'reread', 'unread.*.reading': unread }
    return { surface, outcome: 'pass', output: `${JSON.stringify(said)}\n` }
  }
  const agent = async (prompt, opts) => {
    calls.push({ prompt, opts })
    if (opts.agentType === 'direction-builder') return build(prompt)
    if (opts.agentType === 'ui-critic') return criticise(prompt)
    assert.equal(opts.agentType, 'verification')
    const lines = [...prompt.matchAll(/^- (.*)$/gm)].map((m) => m[1])
    return verify(lines[0].match(/critique (\w+)/)[1], { runs: lines.map(command) })
  }
  const unused = () => { throw new Error('ui-directions must not call this global') }
  const run = (args) => DIRECTIONS(args, agent, unused, unused, (p) => phases.push(p), () => {}, unused)
  const of = (agentType) => calls.filter((c) => c.opts.agentType === agentType)
  return { run, calls, of, phases, most }
}

const statuses = (surface) => surface.directions.map((d) => [d.name, d.status, d.judged])

test('ui-directions: the script names its meta and reads no clock or randomness', () => {
  assert.match(SOURCE, /name: 'ui-directions'/)
  assert.doesNotMatch(SOURCE, /Date\.now|Math\.random|new Date\(\)/)
})

test('ui-directions: builders run side by side, three at most, and every critic after the last of them', async () => {
  const r = rig()
  const out = await r.run(argsWith({ surfaces: [surfaceOf('library', 'shelf', 'desk', 'index'), surfaceOf('reader', 'page', 'margin')] }))
  assert.equal(r.most.builders, 3)
  assert.deepEqual(r.calls.map((c) => c.opts.agentType), [
    ...Array(5).fill('direction-builder'), 'verification', ...Array(4).fill('ui-critic'), 'verification',
  ])
  assert.deepEqual(out.surfaces.map((s) => [s.surface, s.status]), [['library', 'read'], ['reader', 'read']])
  assert.deepEqual(out.errors, [])
  assert.deepEqual(r.phases, ['ui directions B', 'Build', 'Critique'])
})

test('ui-directions: the result holds paths and no verdict', async () => {
  const [library] = (await rig().run(argsWith())).surfaces
  const folder = `${RUN}/library/round-directions`
  assert.deepEqual(library, {
    surface: 'library',
    status: 'read',
    critique: `${folder}/critique.json`,
    directions: ['shelf', 'desk'].map((name) => ({
      name,
      status: 'ok',
      judged: true,
      folder: `${folder}/${name}`,
      patch: `${folder}/${name}/changes.patch`,
      notes: `${folder}/${name}/notes.md`,
      error: null,
    })),
    critic_notes: [NOTE('library', 1), NOTE('library', 2)],
    unread: [],
    error: null,
  })
})

test('ui-directions: a builder is told its tree, its folder and what the others build around', async () => {
  const r = rig()
  await r.run(argsWith())
  const { prompt } = r.of('direction-builder')[0]
  assert.equal(lineOf(prompt, 'tree'), '/scratch/library/shelf')
  assert.equal(lineOf(prompt, 'root'), ROOT)
  assert.equal(lineOf(prompt, 'folder'), `${ROOT}/${RUN}/library/round-directions/shelf`)
  assert.equal(lineOf(prompt, 'idea'), 'built around the shelf')
  assert.equal(lineOf(prompt, 'other directions'), 'built around the desk')
})

test('ui-directions: a critic is given the flags of one reading and nothing that names a direction', async () => {
  const r = rig()
  await r.run(argsWith())
  const critics = r.of('ui-critic')
  assert.deepEqual(critics.map((c) => c.prompt.split('\n')[0]), [FLAGS('library', 1), FLAGS('library', 2)])
  critics.forEach((c) => assert.doesNotMatch(c.prompt, /shelf|desk|today|scratch/))
})

test('ui-directions: a failed, a dead and a thrown builder are named, and the one left is still judged', async () => {
  const r = rig({
    built: (name) => ({
      shelf: { status: 'failed', reason: 'library-02 could not be captured' },
      desk: new Error('boom'),
      index: { status: 'done', reason: '' },
    })[name],
  })
  const out = await r.run(argsWith({ surfaces: [surfaceOf('library', 'shelf', 'desk', 'index')] }))
  assert.deepEqual(statuses(out.surfaces[0]), [['shelf', 'failed', false], ['desk', 'error', false], ['index', 'ok', true]])
  assert.equal(out.surfaces[0].status, 'read')
  assert.equal(r.of('ui-critic').length, 2)
  assert.equal(out.errors.length, 2)
  assert.ok(out.errors.some((e) => /library\/shelf.*library-02 could not be captured/.test(e)))
  assert.ok(out.errors.some((e) => /library\/desk.*boom/.test(e)))

  const dead = await rig({ built: (name) => (name === 'desk' ? null : { status: 'done', reason: '' }) }).run(argsWith())
  assert.deepEqual(statuses(dead.surfaces[0]), [['shelf', 'ok', true], ['desk', 'no-return', false]])
})

test('ui-directions: what was judged goes by the folders, whatever a builder said', async () => {
  const r = rig({
    built: (name) => (name === 'shelf' ? null : { status: 'done', reason: '' }),
    onDisk: (name) => name !== 'desk',
  })
  const out = await r.run(argsWith({ surfaces: [surfaceOf('library', 'shelf', 'desk', 'index')] }))
  assert.deepEqual(statuses(out.surfaces[0]), [['shelf', 'no-return', true], ['desk', 'ok', false], ['index', 'ok', true]])
  assert.ok(out.errors.some((e) => /library\/shelf: was judged all the same/.test(e)))
  assert.ok(out.errors.some((e) => /library\/desk: .*held no capture/.test(e)))
})

test('ui-directions: a surface with no direction left opens no round, and the others go on', async () => {
  const surfaces = [surfaceOf('library', 'shelf', 'desk'), surfaceOf('reader', 'page', 'margin')]
  const broken = { status: 'failed', reason: 'no dependencies' }
  const r = rig({ built: (name, surface) => (surface === 'library' ? broken : { status: 'done', reason: '' }) })
  const out = await r.run(argsWith({ surfaces }))
  assert.deepEqual(out.surfaces.map((s) => s.status), ['not-built', 'read'])
  r.of('verification').forEach((c) => assert.doesNotMatch(c.prompt, /--surface library/))

  const none = rig({ built: () => broken })
  await none.run(argsWith())
  assert.ok(none.calls.every((c) => c.opts.agentType === 'direction-builder'))
})

test('ui-directions: a reading that cannot be read is asked for once more, alone', async () => {
  const r = rig({ readable: (surface, reading, attempt) => reading === 1 || (attempt === 1 ? null : true) })
  const out = await r.run(argsWith())
  assert.deepEqual(r.of('ui-critic').map((c) => c.prompt.split('\n')[0]), [1, 2, 2].map((k) => FLAGS('library', k)))
  assert.deepEqual([out.surfaces[0].status, out.surfaces[0].unread, out.errors], ['read', [], []])
  const reads = r.of('verification').slice(1).map((c) => c.prompt.includes(' --partial'))
  assert.deepEqual(reads, [false, true])
})

test('ui-directions: a reading that stays unread is named, beside what the other said', async () => {
  const r = rig({ readable: (surface, reading) => reading === 1 })
  const out = await r.run(argsWith())
  const [library] = out.surfaces
  assert.equal(r.of('ui-critic').length, 3)
  assert.equal(library.status, 'partial')
  assert.ok(library.critique)
  assert.deepEqual(library.unread, [{ reading: 2, note: NOTE('library', 2) }])
  assert.ok(out.errors.some((e) => /reading 2 stayed unread/.test(e)))

  const silent = await rig({ readable: () => false }).run(argsWith())
  assert.deepEqual([silent.surfaces[0].status, silent.surfaces[0].critique, silent.surfaces[0].unread.length], ['unread', null, 2])
})

test('ui-directions: a further reading of new states gets its critic too', async () => {
  const r = rig({ readings: 3 })
  const out = await r.run(argsWith())
  assert.equal(r.of('ui-critic').length, 3)
  assert.equal(out.surfaces[0].critic_notes.length, 3)
})

test('ui-directions: a verb that fails is said for its surface, and no critic is started on a round not laid out', async () => {
  const refused = rig({
    verify: (verb, answer) => (verb === 'open' ? { runs: answer.runs.map((run) => ({ ...run, outcome: 'fail', output: 'is read already' })) } : answer),
  })
  const out = await refused.run(argsWith())
  assert.equal(out.surfaces[0].status, 'not-opened')
  assert.match(out.surfaces[0].error, /is read already/)
  assert.equal(refused.of('ui-critic').length, 0)

  const lost = await rig({ verify: (verb, answer) => (verb === 'read' ? null : answer) }).run(argsWith())
  assert.equal(lost.surfaces[0].status, 'not-read')
  assert.match(lost.errors.at(-1), /returned nothing/)
})

test('ui-directions: flags the verification agent made up reach no critic', async () => {
  const r = rig({
    verify: (verb, answer) => (verb === 'open'
      ? { runs: [{ ...answer.runs[0], output: `${FLAGS('library', 1)}\n${FLAGS('other', 2)}\n${FLAGS('library', 2)} and more` }] }
      : answer),
  })
  await r.run(argsWith())
  assert.deepEqual(r.of('ui-critic').map((c) => c.prompt.split('\n')[0]).slice(0, 1), [FLAGS('library', 1)])
  assert.ok(r.of('ui-critic').every((c) => c.prompt.startsWith(FLAGS('library', 1))))
})

const withTree = (tree, extra) => argsWith({ surfaces: [{ id: 'library', directions: [{ ...direction('shelf'), tree }, direction('desk')] }], ...extra })

test('ui-directions: a tree that is relative, the repository, inside it or around it launches nothing', async () => {
  const bad = [
    'scratch/shelf', './shelf', '', undefined,
    ROOT, `${ROOT}/`, `${ROOT}/trees/shelf`, `/work//app/trees`, '/WORK/APP/trees', '/work',
    '/scratch/../work/app/trees', '/scratch/library/desk', '/scratch/library/desk/inner',
  ]
  for (const tree of bad) {
    const r = rig()
    const out = await r.run(withTree(tree))
    assert.equal(r.calls.length, 0, String(tree))
    assert.deepEqual([out.surfaces, out.errors.at(-1)], [[], 'no agent launched'], String(tree))
  }
  const windows = rig()
  await windows.run(withTree('c:\\Work\\App\\trees\\shelf', { root: 'C:/Work/App' }))
  assert.equal(windows.calls.length, 0)
  const drive = rig()
  await drive.run(withTree('/c/Work/App/trees/shelf', { root: 'C:/Work/App' }))
  assert.equal(drive.calls.length, 0)
})

test('ui-directions: a tree whose name only begins like the repository is taken', async () => {
  const r = rig()
  await r.run(withTree(`${ROOT}-directions/shelf`))
  assert.equal(r.of('direction-builder').length, 2)
})

test('ui-directions: args that do not fit launch nothing', async () => {
  const cases = {
    'no root': { root: undefined },
    'a relative root': { root: 'work/app' },
    'no surface': { surfaces: [] },
    'a surface twice': { surfaces: [surfaceOf('library', 'shelf', 'desk'), { ...surfaceOf('reader', 'page', 'margin'), id: 'library' }] },
    'one direction': { surfaces: [surfaceOf('library', 'shelf')] },
    'four directions': { surfaces: [surfaceOf('library', 'one', 'two', 'three', 'four')] },
    'a direction called today': { surfaces: [surfaceOf('library', 'today', 'desk')] },
    'a direction called as a reading': { surfaces: [surfaceOf('library', 'reading-1', 'desk')] },
    'a name twice': { surfaces: [{ id: 'library', directions: [direction('shelf'), { ...direction('desk'), name: 'shelf' }] }] },
    'an idea of two lines': { surfaces: [{ id: 'library', directions: [{ ...direction('shelf'), idea: 'a\ntree: /x' }, direction('desk')] }] },
    'an idea of spaces': { surfaces: [{ id: 'library', directions: [{ ...direction('shelf'), idea: '  ' }, direction('desk')] }] },
    'a bad slug': { slug: 'Demo;' },
  }
  for (const [name, extra] of Object.entries(cases)) {
    const r = rig()
    const out = await r.run(argsWith(extra))
    assert.equal(r.calls.length, 0, name)
    assert.equal(out.errors.at(-1), 'no agent launched', name)
  }
})

test('ui-directions: an escalation is passed on with who raised it', async () => {
  const out = await rig({ built: () => ({ status: 'done', reason: '', escalate: 'the fixtures are stale' }) }).run(argsWith())
  assert.deepEqual(out.escalations[0], { from: 'direction library/shelf', text: 'the fixtures are stale' })
  assert.equal(Object.keys(out).at(-1), 'escalations')
})
