// Runs the saved Workflow script ui-judge.js under stubbed runtime globals.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './load.mjs'

const { source: SOURCE, script: JUDGE } = load('ui-judge.js')

const PAIRS = 'claude/skills/ui-critique/pairs'
const OUT = '.implement-runs/critic-test/first'
const NAMES = [...Array.from({ length: 12 }, (_, i) => String(i + 1).padStart(2, '0')), 'breaks/1', 'breaks/2', 'breaks/3']
const ALL = NAMES.map((name) => `${PAIRS}/${name}`)
const NOTE = (name, reading) => `${OUT}/${name}-${reading}.md`
const FLAGS = (name, reading) => `--pair ${PAIRS}/${name} --reading ${reading} --out ${OUT}`

const flagsOf = (prompt) => prompt.split('\n')[0]
const asked = (prompt) => {
  const [, name, reading] = flagsOf(prompt).match(/\/pairs\/(\S+) --reading (\d) /)
  return { name, reading: Number(reading) }
}

// `answer(name, reading)` is a critic's return; an Error is thrown.
const rig = (answer = (name, reading) => ({ note: NOTE(name, reading) })) => {
  const calls = []
  const phases = []
  const agent = async (prompt, opts) => {
    calls.push({ prompt, opts })
    const { name, reading } = asked(prompt)
    const ret = answer(name, reading)
    if (ret instanceof Error) throw ret
    return ret
  }
  const unused = () => { throw new Error('ui-judge must not call this global') }
  const run = (args) => JUDGE(args, agent, unused, unused, (p) => phases.push(p), () => {}, unused)
  return { run, calls, phases }
}

const argsWith = (extra) => ({ pairs: ALL, run_dir: OUT, ...extra })

test('ui-judge: the script names its meta and reads no clock or randomness', () => {
  assert.match(SOURCE, /name: 'ui-judge'/)
  assert.doesNotMatch(SOURCE, /Date\.now|Math\.random|new Date\(\)/)
})

test('ui-judge: every folder is judged once in each order, by a critic of its own', async () => {
  const r = rig()
  const out = await r.run(argsWith())
  assert.equal(r.calls.length, 30)
  assert.ok(r.calls.every((c) => c.opts.agentType === 'ui-critic'))
  assert.deepEqual(r.calls.map((c) => flagsOf(c.prompt)).sort(), NAMES.flatMap((n) => [FLAGS(n, 1), FLAGS(n, 2)]).sort())
  assert.deepEqual(out.notes, NAMES.flatMap((n) => [NOTE(n, 1), NOTE(n, 2)]))
  assert.deepEqual([out.died, out.errors], [[], []])
  assert.deepEqual(r.phases, ['ui judge', 'Judge'])
})

test('ui-judge: a prompt holds the flags and nothing that tells one folder from another', async () => {
  const r = rig()
  await r.run(argsWith())
  const rest = new Set(r.calls.map((c) => c.prompt.slice(flagsOf(c.prompt).length)))
  assert.equal(rest.size, 1)
  assert.doesNotMatch([...rest][0], /answer|dull|wrong|part\b|break|planted|clean|better|worse|bold|test|score|\bone\/|\btwo\b/i)
})

test('ui-judge: an entry that carries more than a folder launches nothing', async () => {
  const extras = [
    { dir: ALL[0], better: 'two' },
    { dir: ALL[12], kind: 'break' },
    [ALL[0]],
    `${ALL[0]} dull`,
    `${ALL[0]}\nbetter: two`,
    `${ALL[0]};ls`,
    `${ALL[0]}$(ls)`,
  ]
  for (const extra of extras) {
    const r = rig()
    const out = await r.run(argsWith({ pairs: [extra] }))
    assert.equal(r.calls.length, 0, JSON.stringify(extra))
    assert.deepEqual([out.notes, out.died, out.errors.at(-1)], [[], [], 'no agent launched'])
  }
})

test('ui-judge: a critic that dies is named with its reading, and the others go on', async () => {
  const bad = {
    '03 1': null,
    '07 2': new Error('boom'),
    'breaks/2 1': { note: '' },
    '11 2': { note: 'surface-args failed' },
    '12 1': { note: NOTE('12', 2) },
  }
  const out = await rig((name, reading) => {
    const key = `${name} ${reading}`
    return key in bad ? bad[key] : { note: NOTE(name, reading) }
  }).run(argsWith())
  assert.equal(out.notes.length, 25)
  assert.deepEqual(out.died.map((d) => `${d.pair} ${d.reading}`), ['03 1', '07 2', '11 2', '12 1', 'breaks/2 1'])
  assert.deepEqual(out.died[0], { pair: '03', reading: 1, note: NOTE('03', 1), error: 'its critic returned nothing' })
  assert.match(out.died[1].error, /boom/)
  assert.equal(out.errors.length, 5)
  assert.ok(out.errors.some((e) => /^pair 07, reading 2: .*boom/.test(e)))
})

test('ui-judge: a long reason is folded and cut without splitting a character', async () => {
  const out = await rig(() => new Error(`two\n  lines ${'𝛼'.repeat(300)}`)).run(argsWith({ pairs: [ALL[0]] }))
  assert.equal(out.died[0].error, `its critic failed: two lines ${'𝛼'.repeat(189)}…`)
})

test('ui-judge: a note reported by its full path is taken, and listed as it was asked for', async () => {
  const out = await rig((name, reading) => ({ note: `/work/app/${NOTE(name, reading)}` })).run(argsWith({ pairs: [ALL[0]] }))
  assert.deepEqual(out.notes, [NOTE('01', 1), NOTE('01', 2)])
})

test('ui-judge: a few pairs can be judged again, and a closing slash changes no path', async () => {
  const r = rig()
  const out = await r.run({ pairs: [`${ALL[13]}/`], run_dir: `${OUT}/` })
  assert.deepEqual(r.calls.map((c) => flagsOf(c.prompt)), [FLAGS('breaks/2', 1), FLAGS('breaks/2', 2)])
  assert.deepEqual(out.notes, [NOTE('breaks/2', 1), NOTE('breaks/2', 2)])
})

test('ui-judge: args that do not fit launch nothing', async () => {
  const cases = {
    'no args': undefined,
    'no pair': argsWith({ pairs: [] }),
    'a pair twice': argsWith({ pairs: [ALL[0], `${ALL[0]}/`] }),
    'two sets with one name': argsWith({ pairs: [ALL[0], 'other/pairs/01'] }),
    'a folder under no pairs': argsWith({ pairs: ['claude/skills/01'] }),
    'the pairs folder itself': argsWith({ pairs: [`${PAIRS}/`] }),
    'a path that climbs': argsWith({ pairs: [`${PAIRS}/../01`] }),
    'a flag for a path': argsWith({ pairs: ['--slug/pairs/01'] }),
    'no run directory': argsWith({ run_dir: undefined }),
    'a run directory with a space': argsWith({ run_dir: 'my runs' }),
    'the root as run directory': argsWith({ run_dir: '/' }),
    'a run directory with a doubled slash': argsWith({ run_dir: '.implement-runs//critic-test/first' }),
    'a pair with a doubled slash': argsWith({ pairs: [`${PAIRS}//01`] }),
  }
  for (const [name, args] of Object.entries(cases)) {
    const r = rig()
    const out = await r.run(args)
    assert.equal(r.calls.length, 0, name)
    assert.equal(out.errors.at(-1), 'no agent launched', name)
  }
})

test('ui-judge: a full result stays small, and an escalation is passed on last', async () => {
  const out = await rig((name, reading) => ({ note: NOTE(name, reading), escalate: name === '05' && reading === 1 ? 'a picture is missing' : '' })).run(argsWith())
  assert.deepEqual(out.escalations, [{ pair: '05', reading: 1, text: 'a picture is missing' }])
  assert.equal(Object.keys(out).at(-1), 'escalations')
  assert.ok(JSON.stringify(out).length < 8000)
})
