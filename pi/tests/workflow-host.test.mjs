// Runs the saved Workflow scripts through the pi host (extensions/claude-compat/workflow-host.ts)
// with a stubbed `agent`, and checks the return validator the runner applies to a schema.
// Run: node --test pi/tests/ (the pre-commit hook's dispatch tests run these too)

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { announce, findWorkflow, listWorkflows, runWorkflow, statusName } from '../extensions/claude-compat/workflow-host.ts'
import { jsonInText, schemaProblems } from '../extensions/claude-compat/structured.ts'

const host = (respond) => {
  const calls = []
  const logs = []
  const phases = []
  const hooks = {
    agent: async (prompt, opts) => { calls.push({ prompt, opts }); return respond(prompt, opts) },
    log: (m) => logs.push(m),
    phase: (p) => phases.push(p),
  }
  return { hooks, calls, logs, phases }
}

test('every saved workflow is found by name', () => {
  for (const name of ['implement-milestone', 'implement-visual', 'plan-investigate', 'plan-prove', 'plan-review', 'review-pipeline', 'ui-directions', 'ui-judge']) {
    assert.ok(findWorkflow(name, tmpdir()), name)
  }
  assert.equal(findWorkflow('../agents/x', tmpdir()), undefined)
  assert.ok(listWorkflows(tmpdir()).includes('review-pipeline'))
})

test('plan-investigate runs one agent per lens and returns its index', async () => {
  const h = host((prompt, opts) => {
    const id = opts.label.match(/^lens ([a-z]+)/)[1]
    return { id, verdict: 'answered', note: `docs/flows/demo/notes/${id}.md` }
  })
  const index = await runWorkflow('plan-investigate', { slug: 'demo', lenses: [{ id: 'a', question: 'q1' }, { id: 'b', question: 'q2' }] }, h.hooks, tmpdir())
  assert.deepEqual(index.notes.map((n) => [n.id, n.status]), [['a', 'ok'], ['b', 'ok']])
  assert.deepEqual(index.errors, [])
  assert.match(h.phases[0], /investigate/i)
  assert.equal(h.calls[0].opts.agentType, 'plan-investigator')
  assert.equal(h.calls[0].opts.schema.type, 'object')
  // The result crosses out of the vm context as plain data.
  assert.equal(JSON.parse(JSON.stringify(index)).slug, 'demo')
})

test('refused args launch no agent and still return an index', async () => {
  const h = host(() => { throw new Error('must not run') })
  const index = await runWorkflow('plan-investigate', { slug: 'Bad Slug', lenses: [] }, h.hooks, tmpdir())
  assert.equal(h.calls.length, 0)
  assert.equal(index.errors.at(-1), 'no agent launched')
})

test('a thrown agent and a null return become entries, not a rejected run', async () => {
  const h = host((prompt, opts) => {
    if (/^lens a\b/.test(opts.label)) throw new Error('boom')
    return null
  })
  const index = await runWorkflow('plan-investigate', { slug: 'demo', lenses: [{ id: 'a', question: 'q' }, { id: 'b', question: 'q' }] }, h.hooks, tmpdir())
  assert.deepEqual(index.notes.map((n) => n.status), ['error', 'no-return'])
  assert.equal(index.notes[0].error, 'boom')
})

test('workflow() nests, parallel and pipeline swallow throws, and an unknown name rejects', async () => {
  const cwd = mkdtempSync(join(tmpdir(), 'wf-host-'))
  mkdirSync(join(cwd, '.claude', 'workflows'), { recursive: true })
  writeFileSync(join(cwd, '.claude', 'workflows', 'outer.js'), `export const meta = { name: 'outer' }
const par = await parallel([() => agent('p', { agentType: 'x', label: 'p' }), () => { throw new Error('t') }])
const pipe = await pipeline([1, 2], (prev, item, i) => prev + i, (prev, item) => { if (item === 2) throw new Error('s'); return prev * 10 })
const inner = await workflow('inner', { n: args.n })
let unknown = null
try { await workflow('nope', {}) } catch (e) { unknown = e.message }
return { par, pipe, inner, unknown, isArray: Array.isArray(args.list), hasProcess: typeof process }
`)
  writeFileSync(join(cwd, '.claude', 'workflows', 'inner.js'), `export const meta = { name: 'inner' }
const fail = (m) => log(m)
fail('inner ran')
return args.n + 1
`)
  const h = host(() => 'text')
  const out = await runWorkflow('outer', { n: 1, list: [] }, h.hooks, cwd)
  assert.deepEqual(out.par, ['text', null])
  assert.deepEqual(out.pipe, [10, null])
  assert.equal(out.inner, 2)
  assert.match(out.unknown, /unknown workflow nope/)
  assert.equal(out.isArray, true)
  assert.equal(out.hasProcess, 'undefined')
  assert.deepEqual(h.logs, ['inner ran'])
  await assert.rejects(runWorkflow('nope', {}, h.hooks, cwd), /unknown workflow/)
})

test('stage: a run is shown under its first phase title with a later one after it, and by file name without one', async () => {
  const cwd = mkdtempSync(join(tmpdir(), 'wf-stage-'))
  const dir = join(cwd, '.claude', 'workflows')
  mkdirSync(dir, { recursive: true })
  writeFileSync(join(dir, 'staged.js'), `export const meta = { name: 'staged' }
await agent('before', {})
phase('implement ' + args.milestone)
await agent('after', {})
phase('Run')
await agent('later', {})
`)
  writeFileSync(join(dir, 'silent.js'), `export const meta = { name: 'silent' }
await agent('only', {})
`)
  const shownAtEachAgent = async (name) => {
    const shown = []
    const stage = {}
    const h = host(() => { shown.push(statusName(name, stage)) })
    await runWorkflow(name, { milestone: 'B' }, { ...h.hooks, phase: (t) => announce(stage, t) }, cwd)
    return shown
  }
  assert.deepEqual(await shownAtEachAgent('staged'), ['staged', 'implement B', 'implement B [Run]'])
  assert.deepEqual(await shownAtEachAgent('silent'), ['silent'])
})

test('schemaProblems covers the keywords the scripts use', () => {
  const schema = {
    type: 'object',
    properties: {
      task: { type: 'integer', minimum: 1 },
      status: { type: 'string', enum: ['done', 'failed'] },
      note: { type: 'string', pattern: '^[^\\r\\n]*$', maxLength: 10 },
      files: { type: 'array', items: { type: 'string' } },
      either: { anyOf: [{ type: 'string' }, { type: 'null' }] },
    },
    required: ['task', 'status'],
    additionalProperties: false,
  }
  assert.deepEqual(schemaProblems(schema, { task: 1, status: 'done', note: 'ok', files: ['a'], either: null }), [])
  const problems = schemaProblems(schema, { task: 0, status: 'x', note: 'a\nb', files: [1], either: 2, extra: true })
  assert.equal(problems.length, 6)
  assert.deepEqual(schemaProblems(schema, { status: 'done' }), ['$: missing required `task`'])
  assert.deepEqual(schemaProblems(schema, []), ['$: expected object, got array'])
})

test('jsonInText reads bare JSON and the last fenced block', () => {
  assert.deepEqual(jsonInText('{"a":1}'), { a: 1 })
  assert.deepEqual(jsonInText('done\n```json\n{"a":2}\n```'), { a: 2 })
  assert.equal(jsonInText('no json'), undefined)
})
