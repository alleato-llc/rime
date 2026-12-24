import { useRef, useState } from "preact/hooks";

export interface Slide {
  /** The picture: /screenshots/<shot>-light.png and -dark.png. */
  shot: string;
  /** On its button. */
  name: string;
  body: string;
  /** The components in the picture. */
  names: string[];
  /** What the picture shows, for someone who cannot see it. */
  alt: string;
}

interface Props {
  label: string;
  slides: Slide[];
}

/** Pictures side by side in a track that scrolls and snaps, so a swipe or a
 *  trackpad moves it with no script; the buttons scroll it too. It never moves
 *  on its own. */
export default function Slides({ label, slides }: Props) {
  const track = useRef<HTMLDivElement>(null);
  const [current, setCurrent] = useState(0);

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
    if (el) setCurrent(Math.round(el.scrollLeft / step(el)));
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
              <ul class="names">
                {s.names.map((n) => (
                  <li key={n}>{n}</li>
                ))}
              </ul>
            </figcaption>
          </figure>
        ))}
      </div>
    </div>
  );
}
