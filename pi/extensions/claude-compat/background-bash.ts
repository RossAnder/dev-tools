// Overrides pi's `bash` with the built-in itself plus Claude Code's `run_in_background`, which
// the implement engine's gate step needs for `tomlctl gate run-list`: the call returns at once,
// the output goes to a file, and the exit arrives as a <task-notification>. Every command also
// gets `CLAUDE_CODE_SESSION_ID`, the name the engines record a run's session under.

import { type ExtensionAPI, createBashToolDefinition, createLocalBashOperations } from "@earendil-works/pi-coding-agent";
import { createWriteStream, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Type } from "typebox";
import { notifyTask, tasks } from "./tasks.ts";

const TAIL_CHARS = 4000;

export function registerBackgroundBash(pi: ExtensionAPI) {
	const options = {
		spawnHook: (c: { command: string; cwd: string; env: NodeJS.ProcessEnv }) => ({
			...c,
			env: { ...c.env, CLAUDE_CODE_SESSION_ID: c.env.PI_SESSION_ID ?? "" },
		}),
	};
	const builtin = createBashToolDefinition(process.cwd(), options);
	let outDir: string | undefined;
	let seq = 0;

	pi.registerTool({
		...builtin,
		description:
			`${builtin.description} With run_in_background the command is started and the call returns at once with a task id and an ` +
			"output file; its exit arrives later as a <task-notification>.",
		parameters: Type.Object({
			...builtin.parameters.properties,
			run_in_background: Type.Optional(Type.Boolean({ description: "Run without waiting; the result arrives as a <task-notification>" })),
		}),
		async execute(callId, p: { command: string; timeout?: number; run_in_background?: boolean }, signal, onUpdate, ctx) {
			if (!p.run_in_background) {
				const def = ctx.cwd === process.cwd() ? builtin : createBashToolDefinition(ctx.cwd, options);
				return def.execute(callId, { command: p.command, timeout: p.timeout }, signal, onUpdate, ctx);
			}
			outDir ??= mkdtempSync(join(tmpdir(), "pi-claude-tasks-"));
			const id = `bash-${++seq}`;
			const file = join(outDir, `${id}.log`);
			const out = createWriteStream(file);
			const controller = new AbortController();
			const started = Date.now();
			let tail = "";
			const sessionId = ctx.sessionManager.getSessionId();
			const label = p.command.split("\n")[0].slice(0, 80);
			tasks.set(id, { kind: "bash", label, stop: () => controller.abort() });

			void createLocalBashOperations()
				.exec(p.command, ctx.cwd, {
					onData: (d) => {
						out.write(d);
						tail = (tail + d.toString()).slice(-TAIL_CHARS);
					},
					signal: controller.signal,
					timeout: p.timeout,
					env: { ...process.env, PI_SESSION_ID: sessionId, CLAUDE_CODE_SESSION_ID: sessionId },
				})
				.then(
					(r) => ({ code: r.exitCode, error: undefined as string | undefined }),
					(e) => ({ code: null, error: String(e?.message ?? e) }),
				)
				.then(async ({ code, error }) => {
					await new Promise((resolve) => out.end(resolve));
					tasks.delete(id);
					const status = controller.signal.aborted ? "stopped" : code === 0 ? "completed" : "failed";
					const how = error ?? (code === null ? "was killed" : `exited with code ${code}`);
					notifyTask(
						pi,
						id,
						{
							"output-file": file,
							status,
							summary: `Background command "${label}" ${how}`,
							usage: `${Math.round((Date.now() - started) / 1000)}s`,
						},
						tail.length >= TAIL_CHARS ? `[last ${TAIL_CHARS} characters; the output file has the rest]\n${tail}` : tail || "(no output)",
						{ status, code },
					);
				});

			return {
				content: [{
					type: "text",
					text: `Command running in the background with task id ${id}. Output is being written to: ${file}\nIts exit arrives as a <task-notification>; end your turn if you have nothing else to do.`,
				}],
				details: undefined,
			};
		},
	});
}
