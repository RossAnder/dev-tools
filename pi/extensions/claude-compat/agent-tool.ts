// The Agent tool under Claude Code's name and arguments: dispatches one claude/ agent as a pi
// subprocess, in the foreground or (run_in_background) with its result delivered later as a
// <task-notification> message, the way the engines expect to "end the turn and resume on the
// notification". SendMessage calls from a running agent are relayed into this session.

import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { homedir } from "node:os";
import { Type } from "typebox";
import { discoverAgents } from "./agents.ts";
import { agentSlots, type AgentRun, runAgent } from "./runner.ts";
import { tasks } from "./tasks.ts";

interface Tracked {
	id: string;
	agent: string;
	description: string;
	started: number;
	state: "running" | AgentRun["status"];
	last?: string;
	controller: AbortController;
}

const tracked = new Map<string, Tracked>();
let seq = 0;

const escape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

export function inheritFrom(ctx: ExtensionContext, pi: ExtensionAPI) {
	const m = ctx.model as { provider?: string; id?: string } | undefined;
	return { model: m?.provider && m?.id ? `${m.provider}/${m.id}` : undefined, thinking: pi.getThinkingLevel() };
}

export function relayMessage(pi: ExtensionAPI, t: { id: string; agent: string }) {
	return (msg: { to: string; message: string; summary?: string }) => {
		pi.sendMessage(
			{
				customType: "claude-agent-message",
				content: `<agent-message from="${t.agent}" task-id="${t.id}" to="${escape(msg.to)}">\n${msg.message}\n</agent-message>`,
				display: true,
				details: { id: t.id, agent: t.agent },
			},
			{ triggerTurn: true, deliverAs: "steer" },
		);
	};
}

function updateStatus(ctx: ExtensionContext | undefined) {
	if (!ctx?.hasUI) return;
	const n = [...tracked.values()].filter((t) => t.state === "running").length;
	const { queued } = agentSlots();
	ctx.ui.setStatus("claude-agents", n ? `agents: ${n} running${queued ? `, ${queued} queued` : ""}` : undefined);
}

const resultText = (t: Tracked, run: AgentRun) =>
	run.status === "completed"
		? run.output || "(the agent returned no text)"
		: `Agent ${run.status}: ${run.error ?? "unknown error"}${run.output ? `\n\nLast output:\n${run.output}` : ""}`;

export function registerAgentTool(pi: ExtensionAPI) {
	let lastCtx: ExtensionContext | undefined;

	pi.registerTool({
		name: "Agent",
		label: "Agent",
		description:
			"Launch a one-shot agent (claude/agents/*.md, or the project's .claude/agents/) in its own pi process with its own context. " +
			"Its final message is the result. With run_in_background the call returns at once and the result arrives later as a " +
			"<task-notification> message; end your turn if you have nothing else to do. Model and effort come from the agent's " +
			"frontmatter; `model` and `name` are ignored.",
		promptSnippet: "Dispatch a one-shot subagent (Claude Code's Agent tool)",
		parameters: Type.Object({
			subagent_type: Type.String({ description: "Agent name, e.g. research-lite" }),
			description: Type.String({ description: "Short (3-5 word) label for the task" }),
			prompt: Type.String({ description: "The full task for the agent" }),
			run_in_background: Type.Optional(Type.Boolean()),
			model: Type.Optional(Type.String({ description: "Ignored: model lives in the agent frontmatter" })),
			name: Type.Optional(Type.String({ description: "Ignored: every dispatch is one-shot" })),
		}),
		async execute(_id, p, signal, onUpdate, ctx) {
			lastCtx = ctx;
			const agents = discoverAgents(ctx.cwd);
			const def = agents.get(p.subagent_type);
			if (!def) throw new Error(`Unknown agent "${p.subagent_type}". Available: ${[...agents.keys()].join(", ")}`);

			const t: Tracked = {
				id: `agent-${++seq}`,
				agent: def.name,
				description: p.description,
				started: Date.now(),
				state: "running",
				controller: new AbortController(),
			};
			tracked.set(t.id, t);
			updateStatus(ctx);
			const notes = [p.model ? "`model` ignored (frontmatter decides)." : "", p.name ? "`name` ignored (dispatches are one-shot)." : ""].filter(Boolean).join(" ");

			const start = (sig: AbortSignal, progress?: (line: string) => void) =>
				runAgent({
					def,
					prompt: p.prompt,
					cwd: ctx.cwd,
					signal: sig,
					inherit: inheritFrom(ctx, pi),
					onProgress: (line) => {
						t.last = line;
						progress?.(line);
					},
					onMessage: relayMessage(pi, t),
				}).then((run) => {
					t.state = run.status;
					updateStatus(lastCtx);
					return run;
				});

			if (!p.run_in_background) {
				const sig = signal ? AbortSignal.any([signal, t.controller.signal]) : t.controller.signal;
				const run = await start(sig, (line) =>
					onUpdate?.({ content: [{ type: "text", text: `${def.name}: ${line}` }], details: { id: t.id, agent: def.name } }),
				);
				tracked.delete(t.id);
				const usage = `[${def.name} · ${run.model ?? "default model"} · ${run.usage.turns} turns · $${run.usage.cost.toFixed(3)}]`;
				return {
					content: [{ type: "text", text: `${resultText(t, run)}\n\n${usage}${notes ? ` ${notes}` : ""}` }],
					details: { id: t.id, agent: def.name },
					isError: run.status !== "completed" ? true : undefined,
				};
			}

			tasks.set(t.id, { kind: "agent", label: `${def.name}: ${p.description}`, stop: () => t.controller.abort() });
			void start(t.controller.signal).then((run) => {
				tasks.delete(t.id);
				const body =
					`<task-notification>\n<task-id>${t.id}</task-id>\n<agent>${def.name}</agent>\n<status>${run.status}</status>\n` +
					`<summary>Agent "${escape(t.description)}" ${run.status}</summary>\n` +
					`<usage>${run.usage.turns} turns, $${run.usage.cost.toFixed(3)}</usage>\n<result>\n${resultText(t, run)}\n</result>\n</task-notification>`;
				pi.sendMessage(
					{ customType: "claude-task-notification", content: body, display: true, details: { id: t.id, agent: def.name, status: run.status } },
					{ triggerTurn: true, deliverAs: "followUp" },
				);
			});
			return {
				content: [{
					type: "text",
					text: `Launched ${t.id} (${def.name}: ${p.description}) in the background. Its result arrives as a <task-notification>; end your turn if you have nothing else to do.${notes ? ` ${notes}` : ""}`,
				}],
				details: { id: t.id, agent: def.name },
			};
		},
	});

	pi.registerCommand("agents", {
		description: "List background agents dispatched in this session; `/agents stop <id|all>` stops them",
		handler: async (args, ctx) => {
			const [verb, which] = (args ?? "").trim().split(/\s+/);
			if (verb === "stop") {
				const hit = [...tracked.values()].filter((t) => t.state === "running" && (which === "all" || t.id === which));
				hit.forEach((t) => t.controller.abort());
				ctx.ui.notify(hit.length ? `Stopping ${hit.map((t) => t.id).join(", ")}` : "No such running agent", "info");
				return;
			}
			const rows = [...tracked.values()].map((t) => {
				const secs = Math.round((Date.now() - t.started) / 1000);
				return `${t.id}  ${t.state.padEnd(9)} ${t.agent} — ${t.description} (${secs}s)${t.state === "running" && t.last ? `\n    ↳ ${t.last}` : ""}`;
			});
			const { running, queued, cap } = agentSlots();
			ctx.ui.notify(`${rows.join("\n") || "No agents dispatched."}\n\nslots: ${running}/${cap} running, ${queued} queued`, "info");
		},
	});

	// Background agents stop through the task registry; a foreground one is only here.
	pi.on("session_shutdown", () => {
		for (const t of tracked.values()) if (t.state === "running") t.controller.abort();
	});
}

/** In a dispatched agent's own process: drop the user-level pi profile (~/.pi/agent/AGENTS.md),
 * which speaks to the orchestrator and would contradict the agent's own rules. */
export function registerAgentSideFilters(pi: ExtensionAPI) {
	const agentDir = `${homedir()}/.pi/agent/`;
	pi.on("before_agent_start", (event) => {
		const opts = event.systemPromptOptions as { contextFiles?: Array<{ path: string }> };
		if (!opts.contextFiles) return;
		const kept = opts.contextFiles.filter((f) => !f.path.startsWith(agentDir));
		opts.contextFiles.splice(0, opts.contextFiles.length, ...kept);
	});
}
