import type { On } from 'claude-code'
import { expect, test } from 'claude-code/testing'

const option = (label: string, description = `Pick ${label}.`) => ({
  label,
  description,
})

const question = (header: string, options: { label: string; description: string }[]) => ({
  question: `Which ${header}?`,
  header,
  options,
  multiSelect: false,
})

const ask = (...questions: ReturnType<typeof question>[]) => ({
  tool: 'AskUserQuestion',
  input: { questions },
})

const two = [option('Keep it (Recommended)'), option('Not now')]

// Stands for the engine beneath the plugin: the plugin's store, versioned,
// held in a map the test reads back, and every tool check allowed.
const engine = (on: On) => {
  const values = new Map<string, unknown>()
  const versions = new Map<string, number>()

  on('store.get', (_, e) => ({
    value: values.get(e.key),
    version: versions.get(e.key) ?? 0,
  }))
  on('store.set', (_, e) => {
    const current = versions.get(e.key) ?? 0
    if (e.ifVersion !== undefined && e.ifVersion !== current) {
      return { value: { isSet: false, version: current } }
    }
    values.set(e.key, e.value)
    versions.set(e.key, current + 1)
    return { value: e.ifVersion === undefined ? undefined : { isSet: true, version: current + 1 } }
  })
  on('tool.check', () => ({ decision: 'allow' }))

  return values
}

test('a conforming four-question call passes', async ($, on) => {
  const store = engine(on)

  const verdict = await $.tool.check(
    ask(
      question('Scope', two),
      question('Order', [option('A'), option('B'), option('C')]),
      question('Name', [option('One'), option('Two'), option('Three'), option('Four')]),
      question('Gate', two),
    ),
  )

  expect(verdict.decision).toBe('allow')
  expect(store.size).toBe(0)
})

test('a description stating a fact passes', async ($, on) => {
  engine(on)

  const verdict = await $.tool.check(
    ask(
      question('Round', [
        option('Use round two', 'the finding does not specify a round'),
        option('Not now'),
      ]),
    ),
  )

  expect(verdict.decision).toBe('allow')
})

test('typing words that ask nothing of the user pass', async ($, on) => {
  engine(on)

  const verdict = await $.tool.check(
    ask(
      question('Shape', [
        option('Keep the type itemised', 'the items describe each type'),
        option('Not now', 'the plan does not specify it'),
      ]),
    ),
  )

  expect(verdict.decision).toBe('allow')
})

test('one option is refused with its fix and counted', async ($, on) => {
  const store = engine(on)

  const verdict = await $.tool.check(ask(question('Scope', [option('Keep it')])))

  expect(verdict.decision).toBe('deny')
  expect(verdict.reason).toMatch(/^Question 'Scope' has 1 option\(s\): give 2 to 4/)
  expect(store.get('denials.option-count')).toBe(1)
})

test('five options are refused with their fix', async ($, on) => {
  const store = engine(on)

  const verdict = await $.tool.check(
    ask(question('Scope', ['A', 'B', 'C', 'D', 'E'].map(l => option(l)))),
  )

  expect(verdict.decision).toBe('deny')
  expect(verdict.reason).toMatch(/^Question 'Scope' has 5 options: give 2 to 4/)
  expect(store.get('denials.option-count')).toBe(1)
})

test('an option asking the user to type is refused, by each phrase', async ($, on) => {
  const store = engine(on)

  const typing = [
    option('Something else', 'Tell me what to change.'),
    option('Type your own'),
    option('Write it', 'you type it in the box'),
    option('Specify a value'),
    option('describe the fix'),
  ]
  for (const bad of typing) {
    const verdict = await $.tool.check(ask(question('Fix', [option('Keep it'), bad])))

    expect(verdict.decision).toBe('deny')
    expect(verdict.reason).toBe(
      `Option '${bad.label}' asks the user to type: drop it and add 'or pick Other and tell me' to the question.`,
    )
  }
  expect(store.get('denials.asks-to-type')).toBe(typing.length)
})

test('a call breaking both rules counts each once', async ($, on) => {
  const store = engine(on)

  const verdict = await $.tool.check(ask(question('Fix', [option('Tell me')])))

  expect(verdict.decision).toBe('deny')
  expect(verdict.reason).toMatch(/has 1 option/)
  expect(store.get('denials.option-count')).toBe(1)
  expect(store.get('denials.asks-to-type')).toBe(1)
})

test('a store that refuses still refuses the call', async ($, on) => {
  on('store.get', () => ({ deny: 'locked' }))
  on('tool.check', () => ({ decision: 'allow' }))

  const verdict = await $.tool.check(ask(question('Scope', [option('Keep it')])))

  expect(verdict.decision).toBe('deny')
  expect(verdict.reason).toMatch(/^Question 'Scope'/)
})

test('another tool is left alone', async ($, on) => {
  on('tool.check', () => ({ decision: 'allow' }))

  const verdict = await $.tool.check({ tool: 'Read', input: { file_path: 'a' } })

  expect(verdict.decision).toBe('allow')
})
