/** The part of a source file between its `// [page]` and `// [/page]` lines.
 *  The page prints code that the repo compiles, not a copy of it; a missing
 *  marker fails the build rather than printing nothing. */
export function excerpt(source: string): string {
  const match = source.match(/^\/\/ \[page\]\n([\s\S]*?)^\/\/ \[\/page\]$/m);
  if (!match) throw new Error("no [page] markers in the imported source");
  return match[1].trimEnd();
}
