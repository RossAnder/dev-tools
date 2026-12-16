// Loads Claude Code agent definitions (`claude/agents/*.md`, and a project's `.claude/agents/`)
// and maps their frontmatter to pi subprocess settings. Model and effort resolve through
// pi/models.json, so tuning stays in the agent frontmatter as dev-tools' CLAUDE.md requires.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { piToolName } from "./names.ts";

const PKG = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const DEV_TOOLS_CLAUDE = join(PKG, "..", "claude");

export interface AgentDef {
	name: string;
	description: string;
	path: string;
	body: string;
	tools?: string[]; // pi names; undefined = pi's default tool set
	model?: string; // provider/id, or undefined to inherit
	thinking?: string;
	omitClaudeMd: boolean;
	skills: string[];
}

interface ModelsConfig {
	models: Record<string, string>;
	effort: Record<string, string>;
	maxConcurrentAgents?: number;
}

export function loadModelsConfig(): ModelsConfig {
	try {
		return JSON.parse(readFileSync(join(PKG, "models.json"), "utf8"));
	} catch {
		return { models: {}, effort: {} };
	}
}

// Minimal YAML frontmatter: `key: scalar`, quoted scalars, and `key:` followed by `- item` lines.
export function parseFrontmatter(src: string): { fm: Record<string, string | string[]>; body: string } {
	const m = src.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/);
	if (!m) return { fm: {}, body: src };
	const fm: Record<string, string | string[]> = {};
	let listKey: string | undefined;
	for (const line of m[1].split(/\r?\n/)) {
		const item = line.match(/^\s+-\s+(.*)$/);
		if (item && listKey) {
			(fm[listKey] as string[]).push(unquote(item[1]));
			continue;
		}
		const kv = line.match(/^([A-Za-z_][\w-]*):\s*(.*)$/);
		if (!kv) continue;
		if (kv[2] === "") {
			listKey = kv[1];
			fm[listKey] = [];
		} else {
			listKey = undefined;
			fm[kv[1]] = unquote(kv[2]);
		}
	}
	return { fm, body: src.slice(m[0].length) };
}

const unquote = (s: string) => s.trim().replace(/^(['"])(.*)\1$/, "$2");
const asList = (v: string | string[] | undefined): string[] =>
	v === undefined ? [] : Array.isArray(v) ? v : v.split(",").map((s) => s.trim()).filter(Boolean);

function toDef(path: string, cfg: ModelsConfig): AgentDef | undefined {
	const { fm, body } = parseFrontmatter(readFileSync(path, "utf8"));
	const name = typeof fm.name === "string" ? fm.name : undefined;
	if (!name) return undefined;
	const rawTools = asList(fm.tools);
	const model = typeof fm.model === "string" ? fm.model : undefined;
	const effort = typeof fm.effort === "string" ? fm.effort : undefined;
	return {
		name,
		description: typeof fm.description === "string" ? fm.description : "",
		path,
		body,
		tools: rawTools.length ? [...new Set(rawTools.map(piToolName))] : undefined,
		model: !model || model === "inherit" ? undefined : (cfg.models[model] ?? model),
		thinking: effort ? (cfg.effort[effort] ?? effort) : undefined,
		omitClaudeMd: fm.omitClaudeMd === "true",
		skills: asList(fm.skills),
	};
}

/** Agents by name; a project's `.claude/agents/` overrides dev-tools' `claude/agents/`. */
export function discoverAgents(cwd: string): Map<string, AgentDef> {
	const cfg = loadModelsConfig();
	const out = new Map<string, AgentDef>();
	for (const dir of [join(DEV_TOOLS_CLAUDE, "agents"), join(cwd, ".claude", "agents")]) {
		if (!existsSync(dir)) continue;
		for (const f of readdirSync(dir).filter((f) => f.endsWith(".md")).sort()) {
			try {
				const def = toDef(join(dir, f), cfg);
				if (def) out.set(def.name, def);
			} catch {
				// An unreadable agent file is skipped; it is reported as unknown if dispatched.
			}
		}
	}
	return out;
}

/** The SKILL.md body a `skills:` entry preloads, as Claude Code injects it at agent start. */
export function skillBody(name: string, cwd: string): string | undefined {
	for (const root of [join(cwd, ".claude", "skills"), join(DEV_TOOLS_CLAUDE, "skills")]) {
		const p = join(root, name, "SKILL.md");
		if (existsSync(p)) {
			const { body } = parseFrontmatter(readFileSync(p, "utf8"));
			return `<skill name="${name}" base_directory="${dirname(p)}">\n${body.trim()}\n</skill>`;
		}
	}
	return undefined;
}
