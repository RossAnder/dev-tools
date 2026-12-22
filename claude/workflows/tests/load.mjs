// Loads a saved Workflow script for the tests beside this file. A script's
// top-level `return` makes it unimportable as a module, so it is loaded as the
// body of an AsyncFunction whose parameters are the runtime's globals, in the
// order of GLOBALS, and its `return` becomes the value that function resolves to.

import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const WORKFLOWS = join(dirname(fileURLToPath(import.meta.url)), '..')
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor
const GLOBALS = ['args', 'agent', 'parallel', 'pipeline', 'phase', 'log', 'workflow']

export const load = (file) => {
  const source = readFileSync(join(WORKFLOWS, file), 'utf8')
  const meta = /^export const meta\b/m
  assert.match(source, meta, `${file} must open its meta with \`export const meta\``)
  const body = source.replace(meta, 'const meta')
  assert.doesNotMatch(body, /^export\b/m, `${file} exports something besides meta, which this loader cannot strip`)
  return { source, script: new AsyncFunction(...GLOBALS, body) }
}
