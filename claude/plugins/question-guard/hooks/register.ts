import type { Register } from 'claude-code'

type Rule = 'option-count' | 'asks-to-type'

type Breach = { rule: Rule; reason: string }

type Option = { label?: unknown; description?: unknown }

type Question = { header?: unknown; question?: unknown; options?: unknown }

const TYPING_ANYWHERE = /\b(tell me|type your|type it)\b/i
const TYPING_FIRST_WORD = /^\s*(specify|describe)\b/i

const text = (value: unknown): string => (typeof value === 'string' ? value : '')

const named = (q: Question): string =>
  text(q.header) || text(q.question) || 'a question'

const asksToType = (option: Option): boolean =>
  TYPING_ANYWHERE.test(text(option.label)) ||
  TYPING_ANYWHERE.test(text(option.description)) ||
  TYPING_FIRST_WORD.test(text(option.label))

// Option count is judged before typing, so a call breaking both is refused
// for the count first; each rule it breaks is still counted.
export const breaches = (input: unknown): Breach[] => {
  const questions = (input as { questions?: unknown } | null)?.questions
  if (!Array.isArray(questions)) return []

  const found: Breach[] = []
  for (const q of questions as Question[]) {
    const options = Array.isArray(q?.options) ? (q.options as Option[]) : []
    if (options.length < 2 || options.length > 4) {
      found.push({
        rule: 'option-count',
        reason:
          options.length < 2
            ? `Question '${named(q)}' has ${options.length} option(s): give 2 to 4, adding a leave-it option such as 'Not now', or ask it in plain chat.`
            : `Question '${named(q)}' has ${options.length} options: give 2 to 4, merging or dropping the rest, or split it into two questions.`,
      })
    }
  }
  for (const q of questions as Question[]) {
    const options = Array.isArray(q?.options) ? (q.options as Option[]) : []
    const typed = options.find(asksToType)
    if (typed) {
      found.push({
        rule: 'asks-to-type',
        reason: `Option '${text(typed.label)}' asks the user to type: drop it and add 'or pick Other and tell me' to the question.`,
      })
    }
  }
  return found
}

export const register: Register = on => {
  on('tool.check', { tool: 'AskUserQuestion' }, async ($, e, next) => {
    const found = breaches(e.input)
    const first = found[0]
    if (first === undefined) return next(e)

    const rules = [...new Set(found.map(b => b.rule))]
    for (const rule of rules) {
      try {
        const key = `denials.${rule}`
        for (let attempt = 0; attempt < 3; attempt++) {
          const held = await $.store.get(key, { isVersioned: true })
          const count = Number(held.value ?? 0) + 1
          const { isSet } = await $.store.set(key, count, {
            ifVersion: held.version,
          })
          if (isSet) break
        }
      } catch {
        // A count lost to a store error must not let the call through.
      }
    }

    return { decision: 'deny', reason: first.reason }
  }).catch(() => ({
    decision: 'deny',
    reason: 'question-guard could not check this question: re-ask it with 2 to 4 options, none asking the user to type.',
  }))
}
