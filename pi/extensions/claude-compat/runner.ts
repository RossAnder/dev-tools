// Runs one agent as an isolated `pi --mode json` subprocess, after the pi subagent example.
// Used by the Agent tool and the Workflow tool. A shared semaphore caps how many run at once
// (pi/models.json `maxConcurrentAgents`).

import { spawn } from "node:child_process";
import { appendFileSync, existsSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type AgentDef, loadModelsConfig, skillBody } from "./agents.ts";
import { jsonInText, schemaProblems, STRUCTURED_PROMPT } from "./structured.ts";

export type AgentStatus = "completed" | "failed" | "aborted";

export interface AgentRun {
	status: AgentStatus;
	output: string;
	error?: string;
	model?: string;
	usage: { turns: number; input: number; output: number; cost: number };
	stderr: string;
	/** With `schema`: the validated return, or undefined when the agent gave none that validates. */
	structured?: unknown;
	/** With `schema`: why `structured` is undefined. */
	structuredError?: string;
}

export interface RunOptions {
	def: AgentDef;
	prompt: string;
	cwd: string;
	signal?: AbortSignal;
	/** Parent session's model and thinking level, used when the agent's model is inherited. */
	inherit?: { model?: string; thinking?: string };
	onProgress?: (line: string, run: AgentRun) => void;
	/** A SendMessage the agent sent while still running. */
	onMessage?: (msg: { to: string; message: string; summary?: string }) => void;
	/** JSON Schema of the agent's return; the agent gets a StructuredOutput tool for it. */
	schema?: Record<string, unknown>;
	/** File to record the agent's tool calls in, in the Claude Code transcript shape
	 * `tomlctl agents audit` reads. */
	transcript?: string;
}

const CLAUDE_TOOL: Record<string, string> = { bash: "Bash", read: "Read", write: "Write", edit: "Edit", grep: "Grep", find: "Glob" };

// ---- concurrency -------------------------------------------------------------------------

let running = 0;
const waiters: Array<() => void> = [];
const cap = () => Math.max(1, Number(process.env.PI_CLAUDE_COMPAT_MAX_AGENTS) || loadModelsConfig().maxConcurrentAgents || 16);

async function acquire(signal?: AbortSignal): Promise<void> {
	if (running < cap()) {
		running++;
		return;
	}
	await new Promise<void>((resolve, reject) => {
		const go = () => {
			signal?.removeEventListener("abort", stop);
			running++;
			resolve();
		};
		const stop = () => {
			const i = waiters.indexOf(go);
			if (i >= 0) waiters.splice(i, 1);
			reject(new Error("aborted while queued"));
		};
		waiters.push(go);
		signal?.addEventListener("abort", stop, { once: true });
	});
}

function release() {
	running--;
	waiters.shift()?.();
}

export const agentSlots = () => ({ running, queued: waiters.length, cap: cap() });

// ---- invocation --------------------------------------------------------------------------

function piInvocation(args: string[]): { command: string; args: string[] } {
	const script = process.argv[1];
	const virtual = script?.startsWith("/$bunfs/root/") || /^[A-Za-z]:[\\/]~BUN[\\/]root[\\/]/.test(script ?? "");
	if (script && !virtual && existsSync(script)) return { command: process.execPath, args: [script, ...args] };
	if (!/^(node|bun)(\.exe)?$/i.test(process.execPath.split(/[\\/]/).pop() ?? "")) return { command: process.execPath, args };
	return { command: "pi", args };
}

function systemPrompt(def: AgentDef, cwd: string, structured: boolean): string {
	const preloaded = def.skills.map((s) => skillBody(s, cwd)).filter(Boolean);
	return [
		`You are the \`${def.name}\` agent, dispatched one-shot by an orchestrator. Your final message is your whole return to it.`,
		def.body.trim(),
		preloaded.length ? `## Preloaded skills\n\nThese skills are already loaded; do not invoke them again.\n\n${preloaded.join("\n\n")}` : "",
		structured ? STRUCTURED_PROMPT : "",
	].filter(Boolean).join("\n\n");
}

const lastText = (content: any[]): string =>
	(content ?? []).filter((p) => p.type === "text").map((p) => p.text).join("\n").trim();

export async function runAgent(o: RunOptions): Promise<AgentRun> {
	const run: AgentRun = { status: "failed", output: "", usage: { turns: 0, input: 0, output: 0, cost: 0 }, stderr: "" };
	try {
		await acquire(o.signal);
	} catch {
		return { ...run, status: "aborted", error: "aborted before it started" };
	}
	const dir = mkdtempSync(join(tmpdir(), "pi-claude-agent-"));
	const promptFile = join(dir, "system.md");
	const mailbox = join(dir, "mailbox.jsonl");
	const schemaFile = join(dir, "schema.json");
	const resultFile = join(dir, "result.json");
	writeFileSync(promptFile, systemPrompt(o.def, o.cwd, !!o.schema), { mode: 0o600 });
	writeFileSync(mailbox, "");
	if (o.schema) writeFileSync(schemaFile, JSON.stringify(o.schema));
	const record = (message: unknown) => {
		if (!o.transcript) return;
		try {
			appendFileSync(o.transcript, JSON.stringify({ timestamp: new Date().toISOString(), agent: o.def.name, message }) + "\n");
		} catch {}
	};
	record({ role: "user", content: [{ type: "text", text: o.prompt }] });

	const model = o.def.model ?? o.inherit?.model;
	const thinking = o.def.thinking ?? (o.def.model ? undefined : o.inherit?.thinking);
	const args = ["--mode", "json", "-p", "--no-session"];
	if (model) args.push("--model", model);
	if (thinking) args.push("--thinking", thinking);
	if (o.def.tools) args.push("--tools", [...o.def.tools, ...(o.schema ? ["StructuredOutput"] : [])].join(","));
	if (o.def.omitClaudeMd) args.push("--no-context-files");
	args.push("--append-system-prompt", promptFile, o.prompt);
	run.model = model;

	let mailboxOffset = 0;
	const drainMailbox = () => {
		try {
			if (statSync(mailbox).size <= mailboxOffset) return;
			const buf = readFileSync(mailbox);
			const fresh = buf.subarray(mailboxOffset).toString("utf8");
			const complete = fresh.slice(0, fresh.lastIndexOf("\n") + 1);
			mailboxOffset += Buffer.byteLength(complete);
			for (const line of complete.split("\n").filter(Boolean)) {
				try {
					o.onMessage?.(JSON.parse(line));
				} catch {}
			}
		} catch {}
	};

	try {
		const outcome = await new Promise<{ code: number | null; signal: string | null; error?: Error; aborted: boolean }>((resolve) => {
			const inv = piInvocation(args);
			let aborted = false;
			let buffer = "";
			const proc = spawn(inv.command, inv.args, {
				cwd: o.cwd,
				stdio: ["ignore", "pipe", "pipe"],
				env: {
					...process.env,
					PI_CLAUDE_COMPAT_AGENT: o.def.name,
					PI_CLAUDE_COMPAT_MAILBOX: mailbox,
					...(o.schema ? { PI_CLAUDE_COMPAT_SCHEMA: schemaFile, PI_CLAUDE_COMPAT_RESULT: resultFile } : {}),
				},
			});
			const poll = setInterval(drainMailbox, 1000);
			const onAbort = () => {
				aborted = true;
				proc.kill("SIGTERM");
				setTimeout(() => proc.exitCode === null && proc.kill("SIGKILL"), 5000);
			};
			if (o.signal?.aborted) onAbort();
			else o.signal?.addEventListener("abort", onAbort, { once: true });

			const onLine = (line: string) => {
				if (!line.trim()) return;
				let e: any;
				try {
					e = JSON.parse(line);
				} catch {
					return;
				}
				if (e.type === "tool_execution_start") {
					const a = e.args ?? {};
					const hint = a.command ?? a.path ?? a.pattern ?? a.query ?? a.url ?? a.skill ?? "";
					o.onProgress?.(`${e.toolName}${hint ? ` ${String(hint).split("\n")[0].slice(0, 80)}` : ""}`, run);
					record({ role: "assistant", content: [{ type: "tool_use", id: e.toolCallId, name: CLAUDE_TOOL[e.toolName] ?? e.toolName, input: a }] });
				}
				if (e.type !== "message_end" || e.message?.role !== "assistant") return;
				const m = e.message;
				run.usage.turns++;
				run.usage.input += m.usage?.input ?? 0;
				run.usage.output += m.usage?.output ?? 0;
				run.usage.cost += m.usage?.cost?.total ?? 0;
				run.model ??= m.model;
				const t = lastText(m.content);
				if (t) run.output = t;
				if (m.stopReason === "error") run.error = m.errorMessage ?? "model error";
				if (m.stopReason === "aborted") aborted = true;
			};
			proc.stdout.on("data", (d) => {
				const lines = (buffer + d.toString()).split("\n");
				buffer = lines.pop() ?? "";
				lines.forEach(onLine);
			});
			proc.stderr.on("data", (d) => {
				run.stderr = (run.stderr + d.toString()).slice(-8000);
			});
			const done = (r: { code: number | null; signal: string | null; error?: Error }) => {
				clearInterval(poll);
				o.signal?.removeEventListener("abort", onAbort);
				if (buffer) onLine(buffer);
				resolve({ ...r, aborted });
			};
			proc.on("error", (error) => done({ code: null, signal: null, error }));
			proc.on("close", (code, signal) => done({ code, signal }));
		});
		drainMailbox();

		if (outcome.aborted) {
			run.status = "aborted";
			run.error ??= "aborted";
		} else if (outcome.error) {
			run.error = `failed to start pi: ${outcome.error.message}`;
		} else if (outcome.code !== 0 || outcome.signal) {
			run.error ??= `pi exited with ${outcome.signal ?? `code ${outcome.code}`}: ${run.stderr.trim().split("\n").slice(-3).join(" | ")}`;
		} else if (!run.error) {
			run.status = "completed";
		}
		if (run.output) record({ role: "assistant", content: [{ type: "text", text: run.output }] });
		if (o.schema && run.status === "completed") {
			// The tool call is the return; an agent that answered in text instead is still read.
			const value = existsSync(resultFile) ? JSON.parse(readFileSync(resultFile, "utf8")) : jsonInText(run.output);
			const problems = value === undefined ? ["the agent never called StructuredOutput and its final text is not JSON"] : schemaProblems(o.schema, value);
			if (problems.length) run.structuredError = problems.slice(0, 5).join("; ");
			else run.structured = value;
		}
		return run;
	} finally {
		release();
		rmSync(dir, { recursive: true, force: true });
	}
}
