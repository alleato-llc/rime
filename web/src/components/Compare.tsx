import type { Code } from "../lib/code";

interface Props {
  code: Code;
  /** Where the kit's components are, for a link to one's source. */
  source: string;
}

const lines = (text: string) => {
  const n = text.split("\n").length;
  return `${n} ${n === 1 ? "line" : "lines"}`;
};

/** One component written twice: plain iced, then the kit. Where the plain half
 *  would be hundreds of lines, how many the kit's is instead. */
export default function Compare({ code, source }: Props) {
  const { kit, plain, file, note } = code;
  return (
    <figure class={plain || file ? undefined : "one"}>
      {plain && (
        <div>
          <h4>
            iced <span>{lines(plain)}</span>
          </h4>
          <pre class="mono">
            <code>{plain}</code>
          </pre>
        </div>
      )}
      {file && (
        <div>
          <h4>iced</h4>
          <p>
            {note ?? "Nothing in iced does this in a few lines. You would build it from its parts."}
          </p>
          <p>
            The kit's <a href={`${source}/${file}`}>{file}</a> is {code.lines} lines
            of code.
          </p>
        </div>
      )}
      <div>
        <h4>
          rime <span>{lines(kit)}</span>
        </h4>
        <pre class="mono">
          <code>{kit}</code>
        </pre>
      </div>
    </figure>
  );
}
