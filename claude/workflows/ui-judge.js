export const meta = {
  name: 'ui-judge',
  description: 'Show the blind UI critic each stored test pair twice, with the two candidates swapped the second time, each reading leaving one note to be scored by command',
  whenToUse: 'Launched as references/test-set.md of the ui-critique skill says, when the critic or its model has changed, with the folders of the test pairs and an empty run directory as args; not for direct use',
  phases: [
    { title: 'Judge', detail: 'one ui-critic per pair and reading; each writes <run_dir>/<pair>-<reading>.md' },
  ],
}

// `pairs` is one flat list of folders, so this script cannot tell a planted break
// from a pair, and an entry that is not a plain path is refused: whatever else it
// held could reach a critic.
// The result holds paths and no verdict. `notes` lists what the critics say they
// wrote, and `died` each reading that gave no such note, with the reason.
// `tomlctl plan critique score` is what says whether a note can be read.
// Nothing is retried: a second go at a reading is the launcher's to decide.
const SCRIPT_VERSION = '2'
const READINGS = [1, 2]
const REASON_CHARS = 200
// The flags are run in a shell, so a path holds nothing a shell would read.
const PLAIN_PATH = /^[A-Za-z0-9_.\/][A-Za-z0-9_.:\/-]*$/
// A pair's name is its path below the last `pairs/`, as `plan critique score` has it.
const PAIR_NAME = /^(?:.*\/)?pairs\/(.+)$/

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
const index = (notes, died) => ({ notes, died, errors, script_version: SCRIPT_VERSION, escalations })

const trimmed = (path) => path.replace(/\/+$/, '')
const isPlainPath = (path) => matches(PLAIN_PATH, path) && !trimmed(path).replace(/^\//, '').split('/').some((part) => ['', '.', '..'].includes(part))
const nameOf = (dir) => trimmed(dir).match(PAIR_NAME)?.[1]

const argProblems = () => {
  const problems = []
  if (!isPlainPath(a.run_dir)) {
    problems.push(`run_dir ${JSON.stringify(a.run_dir)} must be a path of letters, digits and _.:/- with no empty, \`.\` or \`..\` segment`)
  }
  if (!Array.isArray(a.pairs) || !a.pairs.length) {
    problems.push('pairs must be a non-empty array of folders')
    return problems
  }
  const names = new Set()
  a.pairs.forEach((dir, i) => {
    if (!isPlainPath(dir) || !nameOf(dir)) {
      problems.push(`pairs[${i}] must be the plain path of a folder under a \`pairs/\` folder, and nothing else`)
      return
    }
    const name = nameOf(dir)
    if (names.has(name)) problems.push(`pair ${name} is given twice`)
    names.add(name)
  })
  return problems
}

const problems = argProblems()
if (problems.length) {
  problems.forEach(fail)
  fail('no agent launched')
  return index([], [])
}

const runDir = trimmed(a.run_dir)
const notePath = (name, reading) => `${runDir}/${name}-${reading}.md`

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

const criticPrompt = (dir, reading) => `--pair ${trimmed(dir)} --reading ${reading} --out ${runDir}

${CRITIC_ASK}`

const problemWith = (ret, expected) => {
  if (!ret) return 'its critic returned nothing'
  if (ret.thrown !== undefined) return `its critic failed: ${foldTo(ret.thrown, REASON_CHARS)}`
  const fault = noteFault(ret.note, expected)
  if (fault === 'no-note') return 'its critic named no note'
  if (fault) return `its critic returned ${JSON.stringify(foldTo(ret.note, REASON_CHARS))} and not its note's path`
  return null
}

const judge = async ({ dir, name, reading }) => {
  const label = `pair ${name}, reading ${reading}`
  const ret = await caught(() => agent(criticPrompt(dir, reading), {
    agentType: 'ui-critic',
    schema: CRITIC_SCHEMA,
    label: agentLabel(`judge ${name}`, `reading ${reading}`),
    phase: 'Judge',
  }))
  collectEscalation(label, { pair: name, reading }, ret)
  const note = notePath(name, reading)
  const error = problemWith(ret, note)
  if (error) fail(`${label}: ${error}`)
  return { pair: name, reading, note, error }
}

phase('ui judge')
phase('Judge')
const readings = await Promise.all(
  a.pairs.flatMap((dir) => READINGS.map((reading) => judge({ dir, name: nameOf(dir), reading }))),
)

return index(readings.filter((r) => !r.error).map((r) => r.note), readings.filter((r) => r.error))
