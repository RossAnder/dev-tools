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
const SCRIPT_VERSION = '1'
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
const SUBJECT_CHARS = 60
// `id` alone when there is no subject. Cut by code point, so no surrogate pair splits.
const agentLabel = (id, subject) => {
  const chars = [...(typeof subject === 'string' ? subject.replace(/\s+/g, ' ').trim() : '')]
  if (!chars.length) return id
  const cut = chars.length > SUBJECT_CHARS ? [...chars.slice(0, SUBJECT_CHARS - 1), '…'] : chars
  return [id, cut.join('')].join(' · ')
}
/*
<!-- SHARED-BLOCK:workflow-base END -->
*/
/*
<!-- SHARED-BLOCK:workflow-escalation START -->
*/
// `key` is the entry's field naming what the agent ran for, as `{ lens: id }`.
const collectEscalation = (name, key, ret) => {
  if (!ret || typeof ret.escalate !== 'string' || !ret.escalate.trim()) return
  const text = ret.escalate.trim()
  log(`${name} escalated: ${text}`)
  escalations.push({ ...key, text: text.slice(0, ESCALATION_CHARS) })
}
/*
<!-- SHARED-BLOCK:workflow-escalation END -->
*/

const a = args || {}
const index = (notes, died) => ({ notes, died, errors, script_version: SCRIPT_VERSION, escalations })

const trimmed = (path) => path.replace(/\/+$/, '')
const isPlainPath = (path) => matches(PLAIN_PATH, path) && !trimmed(path).split('/').some((part) => part === '.' || part === '..')
const nameOf = (dir) => trimmed(dir).match(PAIR_NAME)?.[1]

const argProblems = () => {
  const problems = []
  if (!isPlainPath(a.run_dir) || !trimmed(a.run_dir)) {
    problems.push(`run_dir ${JSON.stringify(a.run_dir)} must be a path of letters, digits and _.:/- with no \`.\` or \`..\` segment`)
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
const namesNote = (returned, expected) => {
  const path = returned.replace(/\\/g, '/')
  return path === expected || path.endsWith(`/${expected}`)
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
/*
<!-- SHARED-BLOCK:workflow-short START -->
*/
// Each script sets its own REASON_CHARS.
const short = (text) => {
  const line = String(text).replace(/\s+/g, ' ').trim()
  return line.length > REASON_CHARS ? `${line.slice(0, REASON_CHARS - 1)}…` : line
}
/*
<!-- SHARED-BLOCK:workflow-short END -->
*/

const criticPrompt = (dir, reading) => `--pair ${trimmed(dir)} --reading ${reading} --out ${runDir}

${CRITIC_ASK}`

const problemWith = (ret, expected) => {
  if (!ret) return 'its critic returned nothing'
  if (ret.thrown !== undefined) return `its critic failed: ${short(ret.thrown)}`
  if (typeof ret.note !== 'string' || !ret.note.trim()) return 'its critic named no note'
  if (!namesNote(ret.note.trim(), expected)) return `its critic returned ${JSON.stringify(short(ret.note))} and not its note's path`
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
