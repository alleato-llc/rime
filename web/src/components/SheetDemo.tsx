import { useEffect, useRef, useState } from "preact/hooks";

interface Chapter {
  name: string;
  /** Where it starts, in seconds. */
  at: number;
  body: string;
}

interface Props {
  chapters: Chapter[];
}

type Mode = "light" | "dark";

const ALT =
  "A spreadsheet of orders with five columns, a block of cells selected, and their sum in the status bar.";

/** The recording of the spreadsheet, in the page's theme. It plays while it is
 *  on screen, unless the visitor asked for less motion or paused it; until the
 *  script runs there is a still in its place. */
export default function SheetDemo({ chapters }: Props) {
  const video = useRef<HTMLVideoElement>(null);
  const frame = useRef<HTMLDivElement>(null);
  // Where to carry on from when the theme, and so the file, changes.
  const resume = useRef(0);
  // Whether it should play when seen; a click on pause says no.
  const wanted = useRef(true);
  const [mode, setMode] = useState<Mode | null>(null);
  const [playing, setPlaying] = useState(false);
  const [time, setTime] = useState(0);

  useEffect(() => {
    const root = document.documentElement;
    const read = () => setMode(root.dataset.theme === "dark" ? "dark" : "light");
    read();
    wanted.current = !matchMedia("(prefers-reduced-motion: reduce)").matches;
    const observer = new MutationObserver(read);
    observer.observe(root, { attributeFilter: ["data-theme"] });
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!mode || !frame.current) return;
    const seen = new IntersectionObserver(
      ([entry]) => {
        const v = video.current;
        if (!v) return;
        // A browser may refuse to autoplay; the button is there for that.
        if (entry.isIntersecting && wanted.current) v.play().catch(() => {});
        else v.pause();
      },
      { threshold: 0.4 },
    );
    seen.observe(frame.current);
    return () => seen.disconnect();
  }, [mode]);

  const toggle = () => {
    const v = video.current;
    if (!v) return;
    wanted.current = v.paused;
    if (v.paused) v.play().catch(() => {});
    else v.pause();
  };
  const jump = (at: number) => {
    const v = video.current;
    if (!v) return;
    v.currentTime = at;
    setTime(at);
    wanted.current = true;
    v.play().catch(() => {});
  };

  const current = Math.max(
    0,
    chapters.findLastIndex((c) => time >= c.at - 0.05),
  );

  return (
    <div class="sheet-demo">
      <div class="slides-bar">
        <div class="picker-options" role="group" aria-label="Parts of the recording">
          {chapters.map((c, i) => (
            <button type="button" key={c.name} aria-pressed={i === current} onClick={() => jump(c.at)}>
              {c.name}
            </button>
          ))}
        </div>
        <div class="slides-arrows">
          <button type="button" class="wide" onClick={toggle}>
            {playing ? "Pause" : "Play"}
          </button>
        </div>
      </div>
      <div class="shot-frame" ref={frame}>
        {mode ? (
          <video
            key={mode}
            ref={video}
            src={`/video/sheet-${mode}.mp4`}
            poster={`/video/sheet-${mode}.jpg`}
            width="1520"
            height="1000"
            muted
            loop
            playsInline
            preload="none"
            aria-label={ALT}
            onLoadedMetadata={(e) => (e.currentTarget.currentTime = resume.current)}
            onTimeUpdate={(e) => {
              resume.current = e.currentTarget.currentTime;
              setTime(e.currentTarget.currentTime);
            }}
            onPlay={() => setPlaying(true)}
            onPause={() => setPlaying(false)}
          />
        ) : (
          (["light", "dark"] as const).map((m) => (
            <img
              key={m}
              class={`shot-${m}`}
              src={`/video/sheet-${m}.jpg`}
              width="1520"
              height="1000"
              loading="lazy"
              alt={ALT}
            />
          ))
        )}
      </div>
      <p class="shot-caption">{chapters[current].body}</p>
    </div>
  );
}
