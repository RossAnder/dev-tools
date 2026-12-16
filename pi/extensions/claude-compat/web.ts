// WebSearch and WebFetch under their Claude Code names, so agent and skill prose that names
// them works unchanged under pi.

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { Type } from "typebox";
import { decodeEntities, htmlToMarkdown } from "./html.ts";

const UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";
const FETCH_TIMEOUT_MS = 30_000;
const DEFAULT_MAX_CHARS = 20_000;
const CACHE_TTL_MS = 15 * 60_000;

type Hit = { title: string; url: string; snippet: string };

function withTimeout(signal: AbortSignal | undefined, ms: number): AbortSignal {
	const t = AbortSignal.timeout(ms);
	return signal ? AbortSignal.any([signal, t]) : t;
}

const host = (u: string) => {
	try {
		return new URL(u).hostname.replace(/^www\./, "");
	} catch {
		return "";
	}
};
const matchesDomain = (u: string, d: string) => {
	const h = host(u);
	const want = d.replace(/^www\./, "").toLowerCase();
	return h === want || h.endsWith("." + want);
};

// ---- search providers --------------------------------------------------------------------

async function braveSearch(q: string, n: number, signal: AbortSignal): Promise<Hit[]> {
	const url = `https://api.search.brave.com/res/v1/web/search?q=${encodeURIComponent(q)}&count=${Math.min(n, 20)}`;
	const r = await fetch(url, { signal, headers: { Accept: "application/json", "X-Subscription-Token": process.env.BRAVE_API_KEY! } });
	if (!r.ok) throw new Error(`Brave search HTTP ${r.status}: ${(await r.text()).slice(0, 200)}`);
	const j: any = await r.json();
	return (j.web?.results ?? []).map((x: any) => ({ title: x.title, url: x.url, snippet: stripHtml(x.description ?? "") }));
}

async function tavilySearch(q: string, n: number, inc: string[], exc: string[], signal: AbortSignal): Promise<Hit[]> {
	const r = await fetch("https://api.tavily.com/search", {
		method: "POST",
		signal,
		headers: { "Content-Type": "application/json", Authorization: `Bearer ${process.env.TAVILY_API_KEY}` },
		body: JSON.stringify({ query: q, max_results: Math.min(n, 20), include_domains: inc, exclude_domains: exc }),
	});
	if (!r.ok) throw new Error(`Tavily search HTTP ${r.status}: ${(await r.text()).slice(0, 200)}`);
	const j: any = await r.json();
	return (j.results ?? []).map((x: any) => ({ title: x.title, url: x.url, snippet: x.content ?? "" }));
}

async function exaSearch(q: string, n: number, inc: string[], exc: string[], signal: AbortSignal): Promise<Hit[]> {
	const body: any = { query: q, numResults: Math.min(n, 20), contents: { highlights: { numSentences: 2 } } };
	if (inc.length) body.includeDomains = inc;
	if (exc.length) body.excludeDomains = exc;
	const r = await fetch("https://api.exa.ai/search", {
		method: "POST",
		signal,
		headers: { "Content-Type": "application/json", "x-api-key": process.env.EXA_API_KEY! },
		body: JSON.stringify(body),
	});
	if (!r.ok) throw new Error(`Exa search HTTP ${r.status}: ${(await r.text()).slice(0, 200)}`);
	const j: any = await r.json();
	return (j.results ?? []).map((x: any) => ({ title: x.title ?? x.url, url: x.url, snippet: (x.highlights ?? []).join(" … ") }));
}

const stripHtml = (s: string) => decodeEntities(s.replace(/<[^>]*>/g, "")).replace(/\s+/g, " ").trim();

async function duckSearch(q: string, signal: AbortSignal): Promise<Hit[]> {
	const r = await fetch("https://html.duckduckgo.com/html/", {
		method: "POST",
		signal,
		headers: { "Content-Type": "application/x-www-form-urlencoded", "User-Agent": UA },
		body: `q=${encodeURIComponent(q)}`,
	});
	if (!r.ok) throw new Error(`DuckDuckGo HTTP ${r.status}`);
	const html = await r.text();
	if (/anomaly|captcha|challenge/i.test(html) && !/result__a/.test(html)) {
		throw new Error("DuckDuckGo refused the query (bot check). Set BRAVE_API_KEY, TAVILY_API_KEY or EXA_API_KEY for a reliable search.");
	}
	const hits: Hit[] = [];
	// One chunk per result, so a snippet is never paired with the next result's link.
	for (const chunk of html.split(/(?=<a[^>]*class="result__a")/).slice(1)) {
		const m = chunk.match(/^<a[^>]*href="([^"]+)"[^>]*>([\s\S]*?)<\/a>/);
		if (!m) continue;
		const snip = chunk.match(/class="result__snippet"[^>]*>([\s\S]*?)<\/(?:a|td|div)>/);
		let url = decodeEntities(m[1]);
		const uddg = url.match(/[?&]uddg=([^&]+)/);
		if (uddg) url = decodeURIComponent(uddg[1]);
		if (url.startsWith("//")) url = "https:" + url;
		if (/duckduckgo\.com\/y\.js/.test(url)) continue; // ad
		hits.push({ title: stripHtml(m[2]), url, snippet: stripHtml(snip?.[1] ?? "") });
	}
	return hits;
}

function provider(): string {
	if (process.env.BRAVE_API_KEY) return "brave";
	if (process.env.TAVILY_API_KEY) return "tavily";
	if (process.env.EXA_API_KEY) return "exa";
	return "duckduckgo";
}

// ---- fetch -------------------------------------------------------------------------------

type Page = { finalUrl: string; status: number; contentType: string; title: string; text: string; at: number };
const cache = new Map<string, Page>();

async function loadPage(url: string, signal: AbortSignal): Promise<Page> {
	const hit = cache.get(url);
	if (hit && Date.now() - hit.at < CACHE_TTL_MS) return hit;
	const r = await fetch(url, {
		signal,
		redirect: "follow",
		headers: { "User-Agent": UA, Accept: "text/html,application/xhtml+xml,application/json,application/xml;q=0.9,text/plain;q=0.8,*/*;q=0.5" },
	});
	const contentType = (r.headers.get("content-type") ?? "").toLowerCase();
	let title = "";
	let text: string;
	if (/pdf|octet-stream|image\/|audio\/|video\/|zip/.test(contentType)) {
		text = `[binary content (${contentType || "unknown type"}), not converted. For a PDF, download it with bash (curl -sL -o /tmp/x.pdf <url>) and run pdftotext, or prefer an HTML form of the page.]`;
	} else {
		const raw = await r.text();
		if (/html|xhtml/.test(contentType) || (!contentType && /^\s*<(!doctype html|html)/i.test(raw))) {
			const md = htmlToMarkdown(raw, r.url || url);
			title = md.title;
			text = md.markdown;
		} else if (/json/.test(contentType)) {
			try {
				text = JSON.stringify(JSON.parse(raw), null, 1);
			} catch {
				text = raw;
			}
		} else {
			text = raw; // XML (arXiv Atom), plain text, markdown, source
		}
	}
	const page = { finalUrl: r.url || url, status: r.status, contentType, title, text, at: Date.now() };
	cache.set(url, page);
	return page;
}

// ---- registration ------------------------------------------------------------------------

export function registerWebTools(pi: ExtensionAPI) {
	pi.registerTool({
		name: "WebSearch",
		label: "Web Search",
		description:
			"Search the web and return result titles, URLs and snippets. Use for current information beyond training data. " +
			"Follow up with WebFetch to read a result. Uses Brave, Tavily or Exa when an API key is set, DuckDuckGo otherwise.",
		promptSnippet: "Search the web (titles, URLs, snippets); read results with WebFetch",
		parameters: Type.Object({
			query: Type.String({ description: "The search query", minLength: 2 }),
			allowed_domains: Type.Optional(Type.Array(Type.String(), { description: "Only return results from these domains" })),
			blocked_domains: Type.Optional(Type.Array(Type.String(), { description: "Never return results from these domains" })),
			max_results: Type.Optional(Type.Number({ description: "Default 10, at most 20" })),
		}),
		async execute(_id, p, signal) {
			const n = Math.max(1, Math.min(p.max_results ?? 10, 20));
			const inc = p.allowed_domains ?? [];
			const exc = p.blocked_domains ?? [];
			const prov = provider();
			const sig = withTimeout(signal, FETCH_TIMEOUT_MS);
			let q = p.query;
			if (prov === "brave" || prov === "duckduckgo") {
				if (inc.length) q += " " + inc.map((d) => `site:${d}`).join(" OR ");
				if (exc.length) q += " " + exc.map((d) => `-site:${d}`).join(" ");
			}
			let hits =
				prov === "brave" ? await braveSearch(q, n, sig)
				: prov === "tavily" ? await tavilySearch(q, n, inc, exc, sig)
				: prov === "exa" ? await exaSearch(q, n, inc, exc, sig)
				: await duckSearch(q, sig);
			if (inc.length) hits = hits.filter((h) => inc.some((d) => matchesDomain(h.url, d)));
			if (exc.length) hits = hits.filter((h) => !exc.some((d) => matchesDomain(h.url, d)));
			hits = hits.slice(0, n);
			const body = hits.length
				? hits.map((h, i) => `${i + 1}. ${h.title}\n   ${h.url}${h.snippet ? `\n   ${h.snippet}` : ""}`).join("\n\n")
				: "No results.";
			return {
				content: [{ type: "text", text: `Web search (${prov}): ${p.query}\n\n${body}` }],
				details: { provider: prov, count: hits.length },
			};
		},
	});

	pi.registerTool({
		name: "WebFetch",
		label: "Web Fetch",
		description:
			"Fetch a URL and return its content: HTML converted to markdown, JSON pretty-printed, XML and text as is. " +
			"Long pages are paginated: pass the returned next offset to continue. `prompt` names what to extract; " +
			"apply it yourself to the returned content. http URLs are upgraded to https.",
		promptSnippet: "Fetch a URL as markdown/JSON/text (paginated)",
		parameters: Type.Object({
			url: Type.String({ description: "Fully qualified URL" }),
			prompt: Type.Optional(Type.String({ description: "What to look for in the page" })),
			offset: Type.Optional(Type.Number({ description: "Character offset to start from (default 0)" })),
			max_chars: Type.Optional(Type.Number({ description: `Characters to return (default ${DEFAULT_MAX_CHARS})` })),
		}),
		async execute(_id, p, signal) {
			let url = p.url.trim();
			if (url.startsWith("http://")) url = "https://" + url.slice(7);
			if (!/^https:\/\//.test(url)) throw new Error(`Not an http(s) URL: ${p.url}`);
			const page = await loadPage(url, withTimeout(signal, FETCH_TIMEOUT_MS));
			const offset = Math.max(0, Math.floor(p.offset ?? 0));
			const max = Math.max(1000, Math.floor(p.max_chars ?? DEFAULT_MAX_CHARS));
			const slice = page.text.slice(offset, offset + max);
			const end = offset + slice.length;
			const head = [
				`URL: ${page.finalUrl}${host(page.finalUrl) !== host(url) ? `  (redirected from ${url})` : ""}`,
				`Status: ${page.status}  Type: ${page.contentType || "unknown"}`,
				page.title ? `Title: ${page.title}` : "",
				`Chars ${offset}-${end} of ${page.text.length}${end < page.text.length ? ` — more: call again with offset ${end}` : ""}`,
				p.prompt ? `Looking for: ${p.prompt}` : "",
			].filter(Boolean).join("\n");
			return {
				content: [{ type: "text", text: `${head}\n\n${slice}` }],
				details: { url: page.finalUrl, status: page.status, total: page.text.length, offset, end },
				isError: page.status >= 400 ? true : undefined,
			};
		},
	});
}
