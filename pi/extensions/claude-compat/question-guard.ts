// question-guard under pi: refuses an AskUserQuestion call that breaks the plugin's rules,
// judged by the plugin's own `breaches()` so the two harnesses cannot drift. Refusals are
// counted per rule in ~/.pi/agent/question-guard.json, as the plugin counts them in its store.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { breaches } from "../../../claude/plugins/question-guard/hooks/register.ts";

const STORE = join(homedir(), ".pi", "agent", "question-guard.json");

function count(rules: string[]) {
	try {
		let s: { denials?: Record<string, number> } = {};
		try {
			s = JSON.parse(readFileSync(STORE, "utf8"));
		} catch {}
		s.denials ??= {};
		for (const r of rules) s.denials[r] = (s.denials[r] ?? 0) + 1;
		writeFileSync(STORE, JSON.stringify(s, null, 2) + "\n");
	} catch {
		// A count lost to a write error must not let the call through.
	}
}

export function registerQuestionGuard(pi: ExtensionAPI) {
	pi.on("tool_call", (event) => {
		if (event.toolName !== "AskUserQuestion") return;
		try {
			const found = breaches(event.input);
			if (!found.length) return;
			count([...new Set(found.map((b) => b.rule))]);
			return { block: true, reason: found[0].reason };
		} catch {
			return { block: true, reason: "question-guard could not check this question: re-ask it with 2 to 4 options, none asking the user to type." };
		}
	});
}
