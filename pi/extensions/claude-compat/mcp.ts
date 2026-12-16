// Registers the MCP servers in pi/mcp.json for every session. A server whose ${VAR} references
// are unset is skipped with a warning rather than registered with a blank credential.
// A server of the same name in ~/.pi/agent/mcp.json or .pi/mcp.json overrides these.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const CONFIG = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "mcp.json");

function expand(value: unknown, missing: Set<string>): unknown {
	if (typeof value === "string") {
		return value.replace(/\$\{([A-Z0-9_]+)\}/gi, (_m, name: string) => {
			const v = process.env[name];
			if (v === undefined || v === "") missing.add(name);
			return v ?? "";
		});
	}
	if (Array.isArray(value)) return value.map((v) => expand(v, missing));
	if (value && typeof value === "object") {
		return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, expand(v, missing)]));
	}
	return value;
}

export function registerMcpServers(pi: ExtensionAPI): string[] {
	const warnings: string[] = [];
	let servers: Record<string, unknown>;
	try {
		servers = JSON.parse(readFileSync(CONFIG, "utf8")).mcpServers ?? {};
	} catch (e) {
		return [`claude-compat: cannot read ${CONFIG}: ${(e as Error).message}`];
	}
	for (const [name, raw] of Object.entries(servers)) {
		const missing = new Set<string>();
		const config = expand(raw, missing) as Record<string, unknown>;
		if (config.enabled !== false && missing.size) {
			warnings.push(`claude-compat: MCP server "${name}" skipped, unset: ${[...missing].join(", ")}`);
			continue;
		}
		try {
			pi.registerMcpServer(name, config as never);
		} catch (e) {
			warnings.push(`claude-compat: MCP server "${name}": ${(e as Error).message}`);
		}
	}
	return warnings;
}
