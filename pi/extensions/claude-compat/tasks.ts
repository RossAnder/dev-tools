// Background tasks of this session (agents, Workflow runs, background shell commands) under one
// id space, so TaskStop can stop any of them, and the <task-notification> message they end with.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { Type } from "typebox";

export interface Task {
	kind: "agent" | "workflow" | "bash";
	label: string;
	stop: () => void;
}

/** Running tasks only: each owner deletes its entry when the task ends. */
export const tasks = new Map<string, Task>();

export const escapeXml = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** Posts a task's end to the conversation and starts a turn on it. Sending fails once the
 * session is gone, which is not an error worth surfacing. */
export function notifyTask(pi: ExtensionAPI, id: string, fields: Record<string, string | undefined>, result: string, details: Record<string, unknown> = {}) {
	const tags = Object.entries(fields)
		.filter(([, v]) => v !== undefined)
		.map(([k, v]) => `<${k}>${escapeXml(v!)}</${k}>`)
		.join("\n");
	try {
		pi.sendMessage(
			{
				customType: "claude-task-notification",
				content: `<task-notification>\n<task-id>${id}</task-id>\n${tags}\n<result>\n${result}\n</result>\n</task-notification>`,
				display: true,
				details: { id, ...details },
			},
			{ triggerTurn: true, deliverAs: "followUp" },
		);
	} catch {}
}

export function registerTaskStop(pi: ExtensionAPI) {
	pi.registerTool({
		name: "TaskStop",
		label: "Task Stop",
		description: "Stop a running background task (an agent, a Workflow run or a background shell command) by the id its launch printed.",
		parameters: Type.Object({ task_id: Type.String({ description: "The task id, e.g. wf-…, agent-3 or bash-2" }) }),
		async execute(_id, p) {
			const t = tasks.get(p.task_id);
			if (!t) throw new Error(`No running task "${p.task_id}". Running: ${[...tasks.keys()].join(", ") || "none"}`);
			t.stop();
			return { content: [{ type: "text", text: `Stopping ${p.task_id} (${t.kind}: ${t.label}). Its notification reports the stop.` }], details: { id: p.task_id } };
		},
	});
	pi.on("session_shutdown", () => {
		for (const t of tasks.values()) t.stop();
	});
}
