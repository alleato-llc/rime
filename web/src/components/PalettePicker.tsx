import { useState } from "preact/hooks";

interface Props {
  /** Palette names, as `theme::builtin_themes()` spells them. */
  palettes: string[];
  initial: string;
}

/** The picture of the dashboard in a palette: demo/examples/site_shots.rs
 *  names its files the same way. */
const src = (name: string) =>
  `/screenshots/dashboard-${name.toLowerCase().replaceAll(" ", "-")}.png`;

/** Pick a built-in palette and see the same screen in it. */
export default function PalettePicker({ palettes, initial }: Props) {
  const [picked, setPicked] = useState(initial);

  return (
    <div class="picker">
      <div class="picker-options" role="group" aria-label="Palette">
        {palettes.map((name) => (
          <button
            key={name}
            type="button"
            aria-pressed={name === picked}
            onClick={() => setPicked(name)}
            // Fetched before the click, so the picture changes at once.
            onPointerEnter={() => (new Image().src = src(name))}
          >
            {name}
          </button>
        ))}
      </div>
      <div class="shot-frame">
        <img
          src={src(picked)}
          width="1520"
          height="1000"
          loading="lazy"
          alt={`A load-test dashboard built from rime components, in the ${picked} palette.`}
        />
      </div>
    </div>
  );
}
