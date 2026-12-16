// Structured returns for Workflow agents. `agent(prompt, {schema})` hands the runner a JSON
// Schema; the agent's subprocess gets a StructuredOutput tool whose arguments are that schema,
// and the call's arguments are the agent's return. The host validates again, so a return never
// depends on how the subprocess checked it.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { readFileSync, writeFileSync } from "node:fs";

type Schema = Record<string, any>;

const typeOf = (v: unknown): string =>
	v === null ? "null" : Array.isArray(v) ? "array" : Number.isInteger(v) ? "integer" : typeof v;

const typeMatches = (want: string, v: unknown): boolean => {
	const got = typeOf(v);
	return want === got || (want === "number" && got === "integer");
};

/** Problems `value` has against `schema`, for the JSON Schema subset the Workflow scripts and
 * `tomlctl review schema` use. An empty list means it validates. */
export function schemaProblems(schema: Schema | undefined, value: unknown, path = "$"): string[] {
	if (!schema || typeof schema !== "object") return [];
	const out: string[] = [];
	if (schema.type !== undefined) {
		const types: string[] = Array.isArray(schema.type) ? schema.type : [schema.type];
		if (!types.some((t) => typeMatches(t, value))) return [`${path}: expected ${types.join(" or ")}, got ${typeOf(value)}`];
	}
	if (schema.enum && !schema.enum.some((e: unknown) => e === value)) out.push(`${path}: ${JSON.stringify(value)} is not one of ${JSON.stringify(schema.enum)}`);
	if ("const" in schema && schema.const !== value) out.push(`${path}: must be ${JSON.stringify(schema.const)}`);
	for (const key of ["anyOf", "oneOf"] as const) {
		if (!Array.isArray(schema[key])) continue;
		const passing = schema[key].filter((s: Schema) => !schemaProblems(s, value, path).length).length;
		if (key === "anyOf" ? passing === 0 : passing !== 1) out.push(`${path}: matches ${passing} of the ${key} alternatives`);
	}
	for (const s of Array.isArray(schema.allOf) ? schema.allOf : []) out.push(...schemaProblems(s, value, path));

	if (typeof value === "string") {
		if (schema.pattern && !new RegExp(schema.pattern).test(value)) out.push(`${path}: does not match /${schema.pattern}/`);
		if (schema.minLength !== undefined && value.length < schema.minLength) out.push(`${path}: shorter than ${schema.minLength}`);
		if (schema.maxLength !== undefined && value.length > schema.maxLength) out.push(`${path}: longer than ${schema.maxLength}`);
	} else if (typeof value === "number") {
		if (schema.minimum !== undefined && value < schema.minimum) out.push(`${path}: below ${schema.minimum}`);
		if (schema.maximum !== undefined && value > schema.maximum) out.push(`${path}: above ${schema.maximum}`);
	} else if (Array.isArray(value)) {
		if (schema.minItems !== undefined && value.length < schema.minItems) out.push(`${path}: fewer than ${schema.minItems} items`);
		if (schema.maxItems !== undefined && value.length > schema.maxItems) out.push(`${path}: more than ${schema.maxItems} items`);
		if (schema.items) value.forEach((v, i) => out.push(...schemaProblems(schema.items, v, `${path}[${i}]`)));
	} else if (value && typeof value === "object") {
		const obj = value as Record<string, unknown>;
		const props: Record<string, Schema> = schema.properties ?? {};
		for (const r of schema.required ?? []) if (!(r in obj)) out.push(`${path}: missing required \`${r}\``);
		for (const [k, v] of Object.entries(obj)) {
			if (props[k]) out.push(...schemaProblems(props[k], v, `${path}.${k}`));
			else if (schema.additionalProperties === false) out.push(`${path}: unexpected property \`${k}\``);
			else if (typeof schema.additionalProperties === "object") out.push(...schemaProblems(schema.additionalProperties, v, `${path}.${k}`));
		}
	}
	return out;
}

/** A tool's arguments must be an object, so any other schema is wrapped under `result`. */
const isObjectSchema = (s: Schema) => s?.type === "object";
const toolSchema = (s: Schema): Schema =>
	isObjectSchema(s) ? s : { type: "object", properties: { result: s }, required: ["result"], additionalProperties: false };

/** The JSON value in an agent's final text: the whole text, or its last fenced block. */
export function jsonInText(text: string): unknown {
	const fences = [...text.matchAll(/```(?:json)?\s*\n([\s\S]*?)\n```/g)].map((m) => m[1]);
	for (const candidate of [text.trim(), ...fences.reverse()]) {
		try {
			return JSON.parse(candidate);
		} catch {}
	}
	return undefined;
}

export const STRUCTURED_PROMPT =
	"## Returning your result\n\nYour return is structured. As your last action, call the `StructuredOutput` tool exactly once; " +
	"its arguments are your whole return to the orchestrator, in place of the final message or JSON object your procedure describes. " +
	"If the call is refused, fix the arguments it names and call it again.";

/** Agent side: registers StructuredOutput from `$PI_CLAUDE_COMPAT_SCHEMA`, writing the accepted
 * arguments to `$PI_CLAUDE_COMPAT_RESULT`. */
export function registerStructuredOutput(pi: ExtensionAPI) {
	const schemaFile = process.env.PI_CLAUDE_COMPAT_SCHEMA;
	const resultFile = process.env.PI_CLAUDE_COMPAT_RESULT;
	if (!schemaFile || !resultFile) return;
	const schema: Schema = JSON.parse(readFileSync(schemaFile, "utf8"));
	pi.registerTool({
		name: "StructuredOutput",
		label: "Structured Output",
		description: "Return your final result to the orchestrator. Call it exactly once, as your last action; its arguments are your whole return.",
		parameters: toolSchema(schema) as any,
		async execute(_id, params) {
			const value = isObjectSchema(schema) ? params : (params as any).result;
			const problems = schemaProblems(schema, value);
			if (problems.length) throw new Error(`Return refused, fix and call again:\n${problems.slice(0, 20).join("\n")}`);
			writeFileSync(resultFile, JSON.stringify(value));
			return { content: [{ type: "text", text: "Return recorded." }], details: {}, terminate: true };
		},
	});
}
