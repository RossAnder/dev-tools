// Dependency-free HTML to markdown, tuned for documentation pages: it keeps headings, links,
// lists, code and tables readable and drops scripts, styles and page chrome.

const NAMED: Record<string, string> = {
	amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", ndash: "–", mdash: "—",
	hellip: "…", lsquo: "‘", rsquo: "’", ldquo: "“", rdquo: "”", copy: "©", reg: "®",
	trade: "™", middot: "·", bull: "•", times: "×", rarr: "→", larr: "←", laquo: "«", raquo: "»",
};

export function decodeEntities(s: string): string {
	return s.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (m, e: string) => {
		if (e[0] === "#") {
			const code = e[1] === "x" || e[1] === "X" ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10);
			return Number.isFinite(code) && code > 0 && code < 0x110000 ? String.fromCodePoint(code) : m;
		}
		return NAMED[e.toLowerCase()] ?? m;
	});
}

const stripTags = (s: string) => s.replace(/<[^>]*>/g, "");

function resolveUrl(href: string, base: string): string {
	try {
		return new URL(decodeEntities(href), base).toString();
	} catch {
		return href;
	}
}

function pickRegion(html: string): { body: string; chrome: boolean } {
	for (const tag of ["main", "article"]) {
		const m = html.match(new RegExp(`<${tag}\\b[^>]*>([\\s\\S]*)</${tag}>`, "i"));
		if (m && stripTags(m[1]).trim().length > 200) return { body: m[1], chrome: false };
	}
	const body = html.match(/<body\b[^>]*>([\s\S]*)<\/body>/i);
	return { body: body ? body[1] : html, chrome: true };
}

export function htmlToMarkdown(html: string, baseUrl: string): { title: string; markdown: string } {
	const titleMatch = html.match(/<title\b[^>]*>([\s\S]*?)<\/title>/i);
	const title = titleMatch ? decodeEntities(stripTags(titleMatch[1])).trim() : "";

	let { body: s, chrome } = pickRegion(html);
	s = s.replace(/<!--[\s\S]*?-->/g, "");
	s = s.replace(/<(script|style|noscript|svg|template|iframe|head|form|button|select)\b[\s\S]*?<\/\1>/gi, "");
	if (chrome) s = s.replace(/<(nav|footer|aside)\b[\s\S]*?<\/\1>/gi, "");

	// Code blocks become placeholders so the whitespace pass below leaves them alone.
	const blocks: string[] = [];
	s = s.replace(/<pre\b[^>]*>([\s\S]*?)<\/pre>/gi, (_m, inner: string) => {
		const lang = inner.match(/class="[^"]*(?:language|lang)-([\w+-]+)/i)?.[1] ?? "";
		const code = decodeEntities(stripTags(inner.replace(/<br\s*\/?>/gi, "\n"))).replace(/\n+$/, "");
		blocks.push("```" + lang + "\n" + code + "\n```");
		return `\n\n\u0000${blocks.length - 1}\u0000\n\n`;
	});

	s = s.replace(/<code\b[^>]*>([\s\S]*?)<\/code>/gi, (_m, c: string) => {
		const t = stripTags(c);
		return t.includes("`") ? "`` " + t + " ``" : "`" + t + "`";
	});
	s = s.replace(/<h([1-6])\b[^>]*>([\s\S]*?)<\/h\1>/gi, (_m, n: string, t: string) =>
		`\n\n${"#".repeat(Number(n))} ${stripTags(t).replace(/\s+/g, " ").trim()}\n\n`);
	s = s.replace(/<a\b[^>]*?href\s*=\s*("([^"]*)"|'([^']*)')[^>]*>([\s\S]*?)<\/a>/gi,
		(_m, _q, h1: string | undefined, h2: string | undefined, text: string) => {
			const label = stripTags(text).replace(/\s+/g, " ").trim();
			const href = h1 ?? h2 ?? "";
			if (!label) return "";
			if (!href || href.startsWith("#") || href.startsWith("javascript:")) return label;
			return `[${label}](${resolveUrl(href, baseUrl)})`;
		});
	s = s.replace(/<img\b[^>]*>/gi, (m) => {
		const alt = m.match(/\balt\s*=\s*"([^"]*)"/i)?.[1]?.trim();
		const src = m.match(/\bsrc\s*=\s*"([^"]*)"/i)?.[1];
		return alt && src ? `![${alt}](${resolveUrl(src, baseUrl)})` : "";
	});
	s = s.replace(/<(strong|b)\b[^>]*>([\s\S]*?)<\/\1>/gi, (_m, _t, c: string) => (c.trim() ? `**${c.trim()}**` : ""));
	s = s.replace(/<(em|i)\b[^>]*>([\s\S]*?)<\/\1>/gi, (_m, _t, c: string) => (c.trim() ? `*${c.trim()}*` : ""));
	s = s.replace(/<li\b[^>]*>/gi, "\n- ");
	s = s.replace(/<br\s*\/?>/gi, "\n");
	s = s.replace(/<hr\b[^>]*>/gi, "\n\n---\n\n");
	s = s.replace(/<\/(td|th)>/gi, " | ");
	s = s.replace(/<tr\b[^>]*>/gi, "\n| ");
	s = s.replace(/<blockquote\b[^>]*>/gi, "\n\n> ");
	s = s.replace(/<\/?(p|div|section|ul|ol|table|thead|tbody|dl|dt|dd|header|figure|figcaption|details|summary)\b[^>]*>/gi, "\n\n");
	s = decodeEntities(stripTags(s));

	s = s
		.split("\n")
		.map((l) => l.replace(/[ \t\u00a0]+/g, " ").trimEnd())
		.map((l) => (l.trim() === "" ? "" : l))
		.join("\n")
		.replace(/\n{3,}/g, "\n\n")
		.replace(/^\n?- *$/gm, "")
		.trim();
	s = s.replace(/\u0000(\d+)\u0000/g, (_m, i: string) => blocks[Number(i)]);
	return { title, markdown: s };
}
