// The code behind a component's name on the page: how it is written with the
// kit, and what that saves. All of it is read from the repo's own files.

import { codeLines, excerpts } from "./excerpt";
import kitSource from "../../../demo/tests/side_by_side/kit.rs?raw";
import plainSource from "../../../demo/tests/side_by_side/plain.rs?raw";

export interface Code {
  kit: string;
  /** The same thing in plain iced, where that is short enough to read. */
  plain?: string;
  /** Otherwise the kit's own source, and how long it is. */
  file?: string;
  lines?: number;
  /** What iced has that is close, and how this differs. */
  note?: string;
}

const kit = excerpts(kitSource);
const plain = excerpts(plainSource);

const widgets = import.meta.glob<string>("../../../rime/src/widgets/*.rs", {
  query: "?raw",
  import: "default",
  eager: true,
});

/** Components that live in a file of another name. */
const files: Record<string, string> = {
  autocomplete_field: "autocomplete",
  suggestion_list: "autocomplete",
  date_field: "date_picker",
  calendar: "date_picker",
  line_chart: "chart",
  sparkline: "chart",
  level_meters: "level_meter",
  player: "transport",
  transport_buttons: "transport",
  seek_bar: "transport",
  volume_control: "transport",
  image_view_fitted: "image_view",
  window_shell: "shell",
  menu_bar: "menu",
};

const notes: Record<string, string> = {
  table:
    "iced has a table too, which builds a widget for every cell. This one draws only the rows in view.",
  split:
    "iced's pane_grid also divides a window, and keeps the layout in a state of its own. Here the size is a number your app holds.",
  secure_input:
    "iced can mask a field too, but the password then travels through your messages as ordinary text. This keeps it in one buffer, wiped when dropped.",
};

/** Not components, so there is nothing to compare: the kit's half is shown
 *  by itself. */
const helpers = new Set([
  "icons::icon",
  "tokens",
  "Appearance",
  "rounded",
  "input_style",
  "pick_style",
  "typography::heading",
]);

function describe(name: string): Code {
  const code: Code = { kit: kit[name] };
  if (plain[name]) return { ...code, plain: plain[name] };
  if (helpers.has(name)) return code;
  const file = `${files[name] ?? name}.rs`;
  const source = widgets[`../../../rime/src/widgets/${file}`];
  if (!source) throw new Error(`no source file for ${name}: looked for ${file}`);
  return { ...code, file, lines: codeLines(source), note: notes[name] };
}

export const code: Record<string, Code> = Object.fromEntries(
  Object.keys(kit).map((name) => [name, describe(name)]),
);

/** The code for the names given, leaving out those that have none. */
export function codeFor(names: string[]): Record<string, Code> {
  return Object.fromEntries(names.filter((n) => code[n]).map((n) => [n, code[n]]));
}
