/**
 * Launch arguments as one editable line: separated by spaces, except inside
 * quotes. Quotes may start in the middle (`--name="a b"`); `""` inside them is
 * a quote. Backslashes mean nothing: they are in every Windows path.
 */
export function splitArgs(text: string): string[] {
  const found = text.match(/(?:"(?:[^"]|"")*(?:"|$)|[^\s"])+/g) ?? [];
  return found.map((arg) => arg.replace(/"((?:[^"]|"")*)(?:"|$)/g, (_, inside: string) => inside.replaceAll('""', '"')));
}

export function joinArgs(args: string[]): string {
  return args.map((a) => (a === "" || /[\s"]/.test(a) ? `"${a.replaceAll('"', '""')}"` : a)).join(" ");
}
