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

/** Every named excerpt in a source file, by name. */
export function excerpts(source: string): Record<string, string> {
  const names = [...source.matchAll(/^ *\/\/ \[page:(.+)\]$/gm)].map((m) => m[1]);
  return Object.fromEntries(names.map((name) => [name, excerpt(source, name)]));
}

/** Lines of code in a Rust file: not blank ones, comments or tests. */
export function codeLines(source: string): number {
  return source
    .split(/^#\[cfg\(test\)\]/m)[0]
    .split("\n")
    .filter((l) => l.trim() && !l.trim().startsWith("//")).length;
}
