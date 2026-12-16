// Claude Code tool names → pi tool names. Shared by ToolSearch and (later) the agent runner,
// which maps an agent's `tools:` frontmatter through the same table.

const BUILTIN: Record<string, string> = {
	Read: "read",
	Write: "write",
	Edit: "edit",
	MultiEdit: "edit",
	Bash: "bash",
	Grep: "grep",
	Glob: "find",
	LS: "ls",
};

// MCP servers Claude Code reaches under a plugin or claude.ai prefix that pi names plainly.
const MCP_SERVER_ALIASES: Array<[RegExp, string]> = [
	[/^mcp__plugin_context7_context7__/, "mcp__context7__"],
	[/^mcp__claude_ai_context7__/i, "mcp__context7__"],
];

/** The pi name for a Claude Code tool name; names pi already uses come back unchanged. */
export function piToolName(name: string): string {
	const n = name.trim();
	if (BUILTIN[n]) return BUILTIN[n];
	if (!n.startsWith("mcp__")) return n;
	let out = n;
	for (const [re, to] of MCP_SERVER_ALIASES) out = out.replace(re, to);
	// pi replaces every character other than letters, digits and `_` in MCP names with `_`.
	const cut = out.indexOf("__", 5);
	if (cut < 0) return out;
	const clean = (s: string) => s.replace(/[^A-Za-z0-9_]/g, "_");
	return `mcp__${clean(out.slice(5, cut))}__${clean(out.slice(cut + 2))}`;
}
