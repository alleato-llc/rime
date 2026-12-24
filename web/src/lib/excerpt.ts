/** The part of a source file between its `// [page:name]` and
 *  `// [/page:name]` lines, moved left to the margin; without a name, between
 *  `// [page]` and `// [/page]`. The page prints code that the repo compiles,
 *  not a copy of it; a missing marker fails the build rather than printing
 *  nothing. */
export function excerpt(source: string, name?: string): string {
  const tag = name ? `page:${name}` : "page";
  const match = source.match(
    new RegExp(`^ *// \\[${tag}\\]\\n([\\s\\S]*?)^ *// \\[/${tag}\\]$`, "m"),
  );
  if (!match) throw new Error(`no [${tag}] markers in the imported source`);
  const lines = match[1].trimEnd().split("\n");
  const margin = Math.min(
    ...lines.filter((l) => l.trim()).map((l) => l.length - l.trimStart().length),
  );
  return lines.map((l) => l.slice(margin)).join("\n");
}
