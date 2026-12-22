// Hosts the saved Workflow scripts (`claude/workflows/*.js`, and a project's
// `.claude/workflows/`). A script imports nothing and ends in a top-level `return`, so it is run
// as the body of an async function in a bare `node:vm` context, given the runtime's globals as
// parameters. This file knows nothing of pi: the caller supplies `agent`, `log` and `phase`.
//
// Semantics follow the runtime's, as claude/workflows/tests/harness.test.mjs states them:
// `parallel` and `pipeline` never reject and turn a throw into null; `workflow` runs another
// script inline with the same hooks.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const DEV_TOOLS_WORKFLOWS = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "claude", "workflows");
const NAME = /^[a-z0-9][a-z0-9-]*$/;
const GLOBALS = ["args", "agent", "parallel", "pipeline", "phase", "log", "workflow"];
const META = /^export const meta\b/m;
const MAX_DEPTH = 4;

export interface AgentOpts {
	agentType?: string;
	schema?: unknown;
	label?: string;
	phase?: string;
}

export interface HostHooks {
	agent: (prompt: string, opts: AgentOpts) => Promise<unknown>;
	log: (msg: string) => void;
	phase: (title: string) => void;
}

const roots = (cwd: string) => [join(cwd, ".claude", "workflows"), DEV_TOOLS_WORKFLOWS];

/** The script file for a Workflow name; a project's `.claude/workflows/` wins. */
export function findWorkflow(name: string, cwd: string): string | undefined {
	if (!NAME.test(name)) return undefined;
	return roots(cwd).map((r) => join(r, `${name}.js`)).find((p) => existsSync(p));
}

export function listWorkflows(cwd: string): string[] {
	const names = roots(cwd).flatMap((r) => (existsSync(r) ? readdirSync(r) : []).filter((f) => f.endsWith(".js")).map((f) => f.slice(0, -3)));
	return [...new Set(names)].sort();
}

/** The text a run is shown under: the first phase title its script announced, its file name until then.
 * Display only; the file name and run id stay the run's keys. */
export const displayName = (name: string, firstPhase?: string): string => firstPhase || name;

/** The phase titles a run has announced: its first and its latest. */
export interface Stage {
	firstPhase?: string;
	phase?: string;
}

export function announce(stage: Stage, title: string): void {
	stage.phase = String(title);
	stage.firstPhase ??= stage.phase;
}

/** The display name, with the latest phase title after it when that differs from the first. */
export const statusName = (name: string, stage: Stage): string =>
	displayName(name, stage.firstPhase) + (stage.phase && stage.phase !== stage.firstPhase ? ` [${stage.phase}]` : "");

const settle = async (run: () => unknown) => {
	try {
		return await run();
	} catch {
		return null;
	}
};

function compile(path: string, context: vm.Context): (...globals: unknown[]) => Promise<unknown> {
	const source = readFileSync(path, "utf8");
	if (!META.test(source)) throw new Error(`${path} does not open its meta with \`export const meta\``);
	const body = source.replace(META, "const meta");
	if (/^(export|import)\b/m.test(body)) throw new Error(`${path} imports or exports something besides meta, which this host cannot run`);
	// The wrapper adds no line before the body, so a stack trace names the script's own lines.
	return vm.runInContext(`(async function (${GLOBALS.join(", ")}) {${body}\n})`, context, { filename: path });
}

/** Runs the named Workflow to its returned value, as plain JSON data. Rejects on an unknown name, a script that
 * does not compile, or a throw the script lets escape. */
export async function runWorkflow(name: string, args: unknown, hooks: HostHooks, cwd: string): Promise<unknown> {
	const context = vm.createContext({ console: { log: hooks.log, warn: hooks.log, error: hooks.log } });
	const parallel = (thunks: Array<() => unknown>) => Promise.all(thunks.map(settle));
	const pipeline = (items: unknown[], ...stages: Array<(previous: unknown, item: unknown, index: number) => unknown>) =>
		Promise.all(items.map((item, index) => settle(async () => {
			let previous = item;
			for (const stage of stages) previous = await stage(previous, item, index);
			return previous;
		})));
	const run = (child: string, childArgs: unknown, depth: number): Promise<unknown> => {
		const path = findWorkflow(child, cwd);
		if (!path) throw new Error(`unknown workflow ${child}; known: ${listWorkflows(cwd).join(", ")}`);
		if (depth > MAX_DEPTH) throw new Error(`workflow ${child} nested deeper than ${MAX_DEPTH}`);
		const nested = (n: string, a: unknown) => run(n, a, depth + 1);
		return compile(path, context)(childArgs, hooks.agent, parallel, pipeline, hooks.phase, hooks.log, nested);
	};
	// The value was built in the vm context; a JSON round trip makes it this realm's.
	const result = await run(name, args, 0);
	return result === undefined ? null : JSON.parse(JSON.stringify(result));
}
