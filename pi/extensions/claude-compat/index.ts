// claude-compat: supplies, under pi, the Claude Code tools and services the claude/ harness
// names, so its skills, commands and agents run with minimal edits. See
// docs/design/pi-harness.md for the full plan.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { registerAgentSideFilters, registerAgentTool } from "./agent-tool.ts";
import { registerBackgroundBash } from "./background-bash.ts";
import { registerMcpServers } from "./mcp.ts";
import { registerQuestionGuard } from "./question-guard.ts";
import { registerStructuredOutput } from "./structured.ts";
import { registerTaskStop } from "./tasks.ts";
import { registerClaudeTools } from "./tools.ts";
import { registerWebTools } from "./web.ts";
import { registerWorkflowTool } from "./workflow.ts";

export default function claudeCompat(pi: ExtensionAPI) {
	registerWebTools(pi);
	registerClaudeTools(pi);
	registerQuestionGuard(pi);
	// A dispatched agent cannot dispatch agents or launch background work, as under Claude Code:
	// its process ends with its final message, so nothing would be left to notify.
	if (process.env.PI_CLAUDE_COMPAT_AGENT) {
		registerAgentSideFilters(pi);
		registerStructuredOutput(pi);
	} else {
		registerAgentTool(pi);
		registerWorkflowTool(pi);
		registerBackgroundBash(pi);
		registerTaskStop(pi);
	}
	const warnings = registerMcpServers(pi);
	if (warnings.length) {
		pi.on("session_start", (_e, ctx) => {
			for (const w of warnings) ctx.ui.notify(w, "warning");
		});
	}
}
