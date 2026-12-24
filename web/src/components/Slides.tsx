import { useId, useRef, useState } from "preact/hooks";
import type { Code } from "../lib/code";
import Compare from "./Compare";

export interface Slide {
  /** The picture: /screenshots/<shot>-light.png and -dark.png. */
  shot: string;
  /** On its button. */
  name: string;
  body: string;
  /** What the picture is made of. A name that has code opens it. */
  names: string[];
  /** What the picture shows, for someone who cannot see it. */
  alt: string;
}

interface Props {
  label: string;
  slides: Slide[];
  /** By name, for the names on these slides. */
  code: Record<string, Code>;
  /** Where the kit's components are, for links to their source. */
  source: string;
  /** The name whose code is open to begin with. */
  initial?: string;
}

/** Pictures side by side in a track that scrolls and snaps, so a swipe or a
 *  trackpad moves it with no script; the buttons scroll it too. It never moves
 *  on its own.
 *
 *  Under a picture are the names of what is in it. One of them at a time opens
 *  its code below the track, so the page shows no code nobody asked for. */
export default function Slides({ label, slides, code, source, initial }: Props) {
  const track = useRef<HTMLDivElement>(null);
  const [current, setCurrent] = useState(0);
  const [open, setOpen] = useState<string | null>(initial ?? null);
  const panel = useId();

  /** From one slide's left edge to the next's: a slide and the gap after it. */
  const step = (el: HTMLElement) => {
    const [first, second] = Array.from(el.children) as HTMLElement[];
    return second ? second.offsetLeft - first.offsetLeft : el.clientWidth;
  };
  const go = (index: number) => {
    const el = track.current;
    if (!el) return;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    el.scrollTo({
      left: index * step(el),
      behavior: still ? "auto" : "smooth",
    });
  };
  const onScroll = () => {
    const el = track.current;
    if (!el) return;
    const now = Math.round(el.scrollLeft / step(el));
    if (now === current) return;
    setCurrent(now);
    // The open code goes with its picture, unless the new one has it too.
    if (open && !slides[now].names.includes(open)) setOpen(null);
  };

  return (
    <div class="slides" role="group" aria-label={`${label}, ${slides.length} pictures`}>
      <div class="slides-bar">
        <div class="picker-options">
          {slides.map((s, i) => (
            <button type="button" key={s.shot} aria-pressed={i === current} onClick={() => go(i)}>
              {s.name}
            </button>
          ))}
        </div>
        <div class="slides-arrows">
          <button type="button" aria-label="Previous" disabled={current === 0} onClick={() => go(current - 1)}>
            ‹
          </button>
          <button type="button" aria-label="Next" disabled={current === slides.length - 1} onClick={() => go(current + 1)}>
            ›
          </button>
        </div>
      </div>
      <div class="slides-track" ref={track} onScroll={onScroll} tabIndex={0} aria-label={label}>
        {slides.map((s) => (
          <figure class="slide" key={s.shot}>
            <div class="shot-frame">
              {(["light", "dark"] as const).map((mode) => (
                <img
                  key={mode}
                  class={`shot-${mode}`}
                  src={`/screenshots/${s.shot}-${mode}.png`}
                  width="960"
                  height="840"
                  loading="lazy"
                  alt={s.alt}
                />
              ))}
            </div>
            <figcaption>
              <h4>{s.name}</h4>
              <p>{s.body}</p>
              <p class="names-hint">Pick a name to see its code</p>
              <ul class="names">
                {s.names.map((n) => (
                  <li key={n}>
                    {code[n] ? (
                      <button
                        type="button"
                        aria-expanded={n === open}
                        aria-controls={panel}
                        onClick={() => setOpen(n === open ? null : n)}
                      >
                        {n}
                      </button>
                    ) : (
                      n
                    )}
                  </li>
                ))}
              </ul>
            </figcaption>
          </figure>
        ))}
      </div>
      <div class="code-panel" id={panel}>
        {open && (
          <>
            <div class="code-panel-bar">
              <b class="mono">{open}</b>
              <button type="button" onClick={() => setOpen(null)}>
                Close
              </button>
            </div>
            <div class="versus">
              <Compare code={code[open]} source={source} />
            </div>
          </>
        )}
      </div>
    </div>
  );
}
