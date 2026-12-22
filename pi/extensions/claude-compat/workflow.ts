// The Workflow tool under Claude Code's name and arguments: launches a saved Workflow script in
// the background and delivers its returned index as a <task-notification>, which is the
// "launch, end the turn, resume on the notification" contract the engines are written to.
// Each `agent()` call is one runner subprocess. There is no journal, so no resume, and a run
// ends with the session that launched it.

import { type ExtensionAPI, type ExtensionContext, getAgentDir } from "@earendil-works/pi-coding-agent";
import { randomBytes } from "node:crypto";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Type } from "typebox";
import { inheritFrom, relayMessage } from "./agent-tool.ts";
import { discoverAgents } from "./agents.ts";
import { runAgent } from "./runner.ts";
import { notifyTask, tasks } from "./tasks.ts";
import { type AgentOpts, displayName, findWorkflow, listWorkflows, runWorkflow } from "./workflow-host.ts";

/** What the conversation sees of a result; the whole of it is in the run's result.json. */
const RESULT_CHARS = 8000;

interface Run {
	id: string;
	name: string;
	dir: string;
	started: number;
	firstPhase?: string;
	phase?: string; // the latest title
	launched: number;
	live: Map<number, string>; // agent number → label and latest tool call
	controller: AbortController;
}

const runs = new Map<string, Run>();

const latestPhase = (r: Run) => (r.phase && r.phase !== r.firstPhase ? ` [${r.phase}]` : "");

function updateStatus(ctx: ExtensionContext | undefined) {
	if (!ctx?.hasUI) return;
	const text = [...runs.values()].map((r) => `${displayName(r.name, r.firstPhase)}${latestPhase(r)}: ${r.live.size} running, ${r.launched} launched`).join(" · ");
	ctx.ui.setStatus("claude-workflows", text || undefined);
}

export function registerWorkflowTool(pi: ExtensionAPI) {
	let lastCtx: ExtensionContext | undefined;

	pi.registerTool({
		name: "Workflow",
		label: "Workflow",
		description:
			"Launch a saved Workflow script (claude/workflows/<name>.js, or the project's .claude/workflows/) in the background. " +
			"The call returns at once with `async_launched`, the run id and a `Transcript dir:` line; the script's returned index " +
			"arrives later as a <task-notification>, so end your turn after any same-turn bookkeeping. There is no journal: " +
			"`resumeFromRunId` is refused, and a run does not outlive this session.",
		promptSnippet: "Launch a saved Workflow script in the background (Claude Code's Workflow tool)",
		parameters: Type.Object({
			name: Type.String({ description: "Workflow name, e.g. implement-milestone" }),
			args: Type.Optional(Type.Any({ description: "The args object the script takes" })),
			resumeFromRunId: Type.Optional(Type.String({ description: "Not supported under pi: launch fresh instead" })),
		}),
		async execute(_id, p, _signal, _onUpdate, ctx) {
			lastCtx = ctx;
			if (p.resumeFromRunId) throw new Error("error: resumeFromRunId is not supported under pi, which keeps no Workflow journal. Launch fresh, without it.");
			if (!findWorkflow(p.name, ctx.cwd)) throw new Error(`error: unknown workflow "${p.name}". Known: ${listWorkflows(ctx.cwd).join(", ")}`);
			let args = p.args;
			if (typeof args === "string") {
				try {
					args = JSON.parse(args);
				} catch {}
			}

			const id = `wf-${Date.now().toString(36)}-${randomBytes(3).toString("hex")}`;
			const dir = join(getAgentDir(), "claude-compat", "workflow-runs", id);
			mkdirSync(dir, { recursive: true });
			writeFileSync(join(dir, "args.json"), JSON.stringify({ name: p.name, args }, null, 2));
			const logFile = join(dir, "log.txt");
			const resultFile = join(dir, "result.json");
			const run: Run = { id, name: p.name, dir, started: Date.now(), launched: 0, live: new Map(), controller: new AbortController() };
			const log = (msg: unknown) => {
				try {
					appendFileSync(logFile, `${new Date().toISOString()} ${String(msg)}\n`);
				} catch {}
			};
			const cwd = ctx.cwd;
			const inherit = inheritFrom(ctx, pi);

			const agent = async (prompt: string, opts: AgentOpts = {}) => {
				if (run.controller.signal.aborted) throw new Error("workflow stopped");
				const agents = discoverAgents(cwd);
				const def = opts.agentType ? agents.get(opts.agentType) : undefined;
				// The wording is the runtime's, which implement-milestone matches to stop its pool.
				if (!def) throw new Error(`Agent type '${opts.agentType}' not found. Available agents: ${[...agents.keys()].join(", ")}`);
				const n = ++run.launched;
				const label = opts.label ?? def.name;
				run.live.set(n, label);
				updateStatus(lastCtx);
				log(`agent-${n} started: ${def.name} (${label})`);
				try {
					const r = await runAgent({
						def,
						prompt,
						cwd,
						signal: run.controller.signal,
						inherit,
						schema: opts.schema as Record<string, unknown> | undefined,
						transcript: join(dir, `agent-${n}.jsonl`),
						onProgress: (line) => run.live.set(n, `${label} ↳ ${line}`),
						onMessage: relayMessage(pi, { id, agent: `${def.name} (${label})` }),
					});
					log(`agent-${n} ${r.status}: ${r.usage.turns} turns, $${r.usage.cost.toFixed(3)}${r.error ? `, ${r.error}` : ""}${r.structuredError ? `, no return: ${r.structuredError}` : ""}`);
					if (r.status !== "completed") throw new Error(r.error ?? `agent ${r.status}`);
					if (!opts.schema) return r.output;
					return r.structured ?? null;
				} finally {
					run.live.delete(n);
					updateStatus(lastCtx);
				}
			};
			const phase = (title: string) => {
				run.phase = String(title);
				run.firstPhase ??= run.phase;
				log(`phase: ${title}`);
				updateStatus(lastCtx);
			};

			runs.set(id, run);
			tasks.set(id, {
				kind: "workflow",
				get label() {
					return displayName(run.name, run.firstPhase);
				},
				stop: () => run.controller.abort(),
			});
			updateStatus(ctx);
			log(`launched ${p.name}`);

			void runWorkflow(p.name, args, { agent, log, phase }, cwd)
				.then(
					(result) => ({ result, error: undefined as string | undefined }),
					(e) => ({ result: undefined, error: String(e?.stack ?? e?.message ?? e) }),
				)
				.then(({ result, error }) => {
					const stopped = run.controller.signal.aborted;
					const status = stopped ? "stopped" : error ? "failed" : "completed";
					const full = error !== undefined && result === undefined ? JSON.stringify({ error }, null, 2) : JSON.stringify(result ?? null, null, 2);
					try {
						writeFileSync(resultFile, full);
					} catch {}
					log(`${status}${error ? `: ${error}` : ""}`);
					runs.delete(id);
					tasks.delete(id);
					updateStatus(lastCtx);
					const shown =
						full.length > RESULT_CHARS
							? `${full.slice(0, RESULT_CHARS)}\n[result truncated at ${RESULT_CHARS} of ${full.length} characters; read the output file for the whole of it]`
							: full;
					notifyTask(
						pi,
						id,
						{
							workflow: p.name,
							status,
							summary: `Workflow "${displayName(run.name, run.firstPhase)}" ${status}${stopped ? "; agents in flight were killed, and the result below is what the script made of that" : ""}`,
							"output-file": resultFile,
							usage: `${run.launched} agents, ${Math.round((Date.now() - run.started) / 1000)}s`,
						},
						shown,
						{ workflow: p.name, status },
					);
				});

			return {
				content: [{
					type: "text",
					text:
						`async_launched\nWorkflow "${p.name}" is running in the background.\nRun id: ${id}\nTask id: ${id}\nTranscript dir: ${dir}\n` +
						"Its result arrives as a <task-notification>; finish this turn's bookkeeping, then end your turn.",
				}],
				details: { id, workflow: p.name, dir },
			};
		},
	});

	pi.registerCommand("workflows", {
		description: "List this session's running Workflow runs and their agents; `/workflows stop <id|all>` stops them",
		handler: async (args, ctx) => {
			const [verb, which] = (args ?? "").trim().split(/\s+/);
			if (verb === "stop") {
				const hit = [...runs.values()].filter((r) => which === "all" || r.id === which);
				hit.forEach((r) => r.controller.abort());
				ctx.ui.notify(hit.length ? `Stopping ${hit.map((r) => r.id).join(", ")}` : "No such running workflow", "info");
				return;
			}
			const rows = [...runs.values()].map((r) => {
				const secs = Math.round((Date.now() - r.started) / 1000);
				const live = [...r.live.entries()].map(([n, l]) => `    agent-${n}  ${l}`).join("\n");
				return `${r.id}  ${displayName(r.name, r.firstPhase)}${latestPhase(r)}  ${r.launched} launched, ${secs}s\n    ${r.dir}${live ? `\n${live}` : ""}`;
			});
			ctx.ui.notify(rows.join("\n") || "No workflow running.", "info");
		},
	});
}
