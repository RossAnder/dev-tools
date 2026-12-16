// Skill, AskUserQuestion, SendMessage and ToolSearch under their Claude Code names and
// argument shapes, so skill and agent prose that calls them works unchanged under pi.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { Type } from "typebox";
import { piToolName } from "./names.ts";

const text = (t: string) => [{ type: "text" as const, text: t }];

// ---- Skill -------------------------------------------------------------------------------

function findSkill(pi: ExtensionAPI, cwd: string, name: string): string | undefined {
	const bare = name.replace(/^\//, "").replace(/^skill:/, "").split(":").pop()!;
	const cmd = pi.getCommands().find((c) => c.source === "skill" && c.name === `skill:${bare}`);
	if (cmd?.sourceInfo.path && existsSync(cmd.sourceInfo.path)) return cmd.sourceInfo.path;
	const roots = [
		join(cwd, ".claude/skills"),
		join(cwd, ".pi/skills"),
		join(cwd, ".agents/skills"),
		join(homedir(), ".pi/agent/skills"),
		join(homedir(), ".agents/skills"),
		join(homedir(), "Dev/dev-tools/claude/skills"),
	];
	for (const r of roots) {
		const p = join(r, bare, "SKILL.md");
		if (existsSync(p)) return p;
	}
	return undefined;
}

function registerSkill(pi: ExtensionAPI) {
	pi.registerTool({
		name: "Skill",
		label: "Skill",
		description:
			"Load a skill's full instructions by name (the same skills listed in the system prompt) and follow them. " +
			"`args` carries the request or arguments for the skill.",
		promptSnippet: "Load a skill's instructions by name (Claude Code's Skill tool)",
		parameters: Type.Object({
			skill: Type.String({ description: "Skill name, e.g. \"tomlctl\" or \"review-method\"" }),
			args: Type.Optional(Type.String({ description: "Arguments or request for the skill" })),
		}),
		async execute(_id, p, _signal, _onUpdate, ctx) {
			const path = findSkill(pi, ctx.cwd, p.skill);
			if (!path) {
				const known = pi.getCommands().filter((c) => c.source === "skill").map((c) => c.name.slice(6));
				throw new Error(`Unknown skill "${p.skill}". Available: ${known.join(", ")}`);
			}
			const body = readFileSync(path, "utf8").replace(/^---\r?\n[\s\S]*?\r?\n---\r?\n/, "");
			const out = [
				`Skill "${p.skill}" loaded. Base directory for this skill: ${dirname(path)}`,
				"Resolve relative paths in it against that directory.",
				"",
				body.trim(),
				p.args ? `\n\nARGUMENTS: ${p.args}` : "",
			].join("\n");
			return { content: text(out), details: { path } };
		},
	});
}

// ---- AskUserQuestion ---------------------------------------------------------------------

const OptionSchema = Type.Object({
	label: Type.String({ description: "Short choice label (1-5 words)" }),
	description: Type.Optional(Type.String({ description: "What picking it means" })),
});
const QuestionSchema = Type.Object({
	question: Type.String({ description: "The full question" }),
	header: Type.Optional(Type.String({ description: "Very short tag shown as the title" })),
	options: Type.Array(OptionSchema, { description: "2 to 4 options; the user can always pick Other and type" }),
	multiSelect: Type.Optional(Type.Boolean({ description: "Allow several options" })),
});

const OTHER = "Other (type an answer)…";
const DONE = "✓ Done";

async function askOne(ui: any, q: any): Promise<string | undefined> {
	const title = q.header ? `${q.header}: ${q.question}` : q.question;
	const labels: string[] = q.options.map((o: any) => (o.description ? `${o.label} — ${o.description}` : o.label));
	if (!q.multiSelect) {
		const pick = await ui.select(title, [...labels, OTHER]);
		if (pick === undefined) return undefined;
		if (pick === OTHER) return ui.input(title, "Your answer");
		return q.options[labels.indexOf(pick)].label;
	}
	const chosen = new Set<number>();
	for (;;) {
		const rows = labels.map((l, i) => `${chosen.has(i) ? "[x]" : "[ ]"} ${l}`);
		const pick = await ui.select(`${title} (toggle, then Done)`, [...rows, OTHER, DONE]);
		if (pick === undefined) return undefined;
		if (pick === DONE) return q.options.filter((_: any, i: number) => chosen.has(i)).map((o: any) => o.label).join(", ");
		if (pick === OTHER) {
			const typed = await ui.input(title, "Your answer");
			const picked = q.options.filter((_: any, i: number) => chosen.has(i)).map((o: any) => o.label);
			return [...picked, typed].filter(Boolean).join(", ");
		}
		const i = rows.indexOf(pick);
		chosen.has(i) ? chosen.delete(i) : chosen.add(i);
	}
}

function registerAsk(pi: ExtensionAPI) {
	pi.registerTool({
		name: "AskUserQuestion",
		label: "Ask User",
		description:
			"Ask the user 1-4 multiple-choice questions and wait for the answers. Each question has 2-4 options; " +
			"the user can always pick Other and type. Use when a decision needs the user's taste or carries real weight.",
		promptSnippet: "Ask the user multiple-choice questions (Claude Code's AskUserQuestion)",
		parameters: Type.Object({ questions: Type.Array(QuestionSchema, { minItems: 1, maxItems: 4 }) }),
		executionMode: "sequential",
		async execute(_id, p, _signal, _onUpdate, ctx) {
			if (!ctx.hasUI) {
				throw new Error("No user is attached to this session (print or agent mode), so AskUserQuestion cannot run. Ask in your final reply instead.");
			}
			const answers: Array<{ question: string; answer: string | null }> = [];
			for (const q of p.questions) {
				const a = await askOne(ctx.ui, q);
				if (a === undefined) {
					answers.push({ question: q.question, answer: null });
					break; // Escape dismisses the rest
				}
				answers.push({ question: q.question, answer: a });
			}
			const lines = answers.map((a) => `"${a.question}" = ${a.answer === null ? "(dismissed: the user declined to answer)" : `"${a.answer}"`}`);
			return { content: text(`User answered:\n${lines.join("\n")}`), details: { answers } };
		},
	});
}

// ---- SendMessage -------------------------------------------------------------------------

// pi agents are one-shot subprocesses, not teammates. When the agent runner sets
// PI_CLAUDE_COMPAT_MAILBOX, a message is appended there for the parent session to relay;
// otherwise there is nobody to send to, and the agent is told to put it in its final reply.
function registerSendMessage(pi: ExtensionAPI) {
	pi.registerTool({
		name: "SendMessage",
		label: "Send Message",
		description: "Send a message to the orchestrator (`main`) of the session that dispatched you, without ending your turn.",
		parameters: Type.Object({
			to: Type.String({ description: "Recipient; `main` is the orchestrator" }),
			message: Type.String({ description: "Message body" }),
			summary: Type.Optional(Type.String()),
		}),
		async execute(_id, p) {
			const mailbox = process.env.PI_CLAUDE_COMPAT_MAILBOX;
			if (!mailbox) {
				return {
					content: text("SendMessage: this session is not a dispatched agent, so there is no orchestrator to message. Put the message in your reply instead."),
					details: { delivered: false },
				};
			}
			appendFileSync(mailbox, JSON.stringify({ at: new Date().toISOString(), to: p.to, summary: p.summary, message: p.message }) + "\n");
			return { content: text(`Message queued for ${p.to}.`), details: { delivered: true } };
		},
	});
}

// ---- ToolSearch --------------------------------------------------------------------------

function registerToolSearch(pi: ExtensionAPI) {
	pi.registerTool({
		name: "ToolSearch",
		label: "Tool Search",
		description:
			"Find tools that are not yet declared to you and declare them for your next call. Query `select:<name>[,<name>…]` " +
			"for exact names (Claude Code names such as mcp__plugin_context7_context7__query-docs are mapped to pi's), or keywords to search.",
		parameters: Type.Object({
			query: Type.String(),
			max_results: Type.Optional(Type.Number({ description: "Default 5" })),
		}),
		async execute(_id, p) {
			const all = pi.getAllTools().filter((t) => t.exposure !== "hidden");
			const byName = new Map(all.map((t) => [t.name, t]));
			const max = Math.max(1, Math.min(p.max_results ?? 5, 20));
			let found: typeof all = [];
			const missing: string[] = [];
			if (p.query.startsWith("select:")) {
				for (const raw of p.query.slice(7).split(",").filter((s) => s.trim())) {
					const t = byName.get(piToolName(raw));
					t ? found.push(t) : missing.push(`${raw.trim()} (pi name ${piToolName(raw)})`);
				}
			} else {
				const terms = p.query.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w.length > 1);
				found = all
					.map((t) => {
						const name = t.name.toLowerCase();
						const desc = (t.description ?? "").toLowerCase();
						const score = terms.reduce((s, w) => s + (name.includes(w) ? 3 : 0) + (desc.includes(w) ? 1 : 0), 0);
						return { t, score };
					})
					.filter((x) => x.score > 0)
					.sort((a, b) => b.score - a.score)
					.slice(0, max)
					.map((x) => x.t);
			}
			const active = new Set(pi.getActiveTools());
			const added = found.filter((t) => !active.has(t.name)).map((t) => t.name);
			if (added.length) pi.setActiveTools([...active, ...added]);
			const lines = found.map((t) => {
				const params = Object.keys((t.parameters as any)?.properties ?? {}).join(", ");
				return `- ${t.name}(${params}): ${(t.description ?? "").split("\n")[0].slice(0, 200)}`;
			});
			const out = [
				found.length ? `Tools available from your next call:\n${lines.join("\n")}` : "No matching tools.",
				missing.length ? `Not found: ${missing.join("; ")}. An MCP server may still be connecting or be disabled (/mcp).` : "",
			].filter(Boolean).join("\n\n");
			return { content: text(out), details: { found: found.map((t) => t.name), added } };
		},
	});
}

export function registerClaudeTools(pi: ExtensionAPI) {
	registerSkill(pi);
	registerAsk(pi);
	registerSendMessage(pi);
	registerToolSearch(pi);
}
