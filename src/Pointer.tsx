import { readableOn } from "./colour";
import type { Settings } from "./engine";
import { shapeOf } from "./shapes";

/** Jack's pointer: the chosen character, small, rounded, one solid colour with a white edge. */
export function Pointer({ shape, ...props }: React.ComponentProps<"svg"> & { shape?: string }) {
  const { body, eyes, line } = shapeOf(shape);
  return (
    <svg width="24" height="26" viewBox="0 0 24 26" aria-hidden="true" {...props}>
      {/* The round line joins soften every corner. The white copy underneath is the edge. */}
      <g className="pointer-body" strokeLinejoin="round">
        <path d={body} fill="white" stroke="white" strokeWidth="6" />
        <path d={body} fill="var(--color-jack)" stroke="var(--color-jack)" strokeWidth="3" />
        {line && <path d={line} fill="none" stroke="var(--color-on-jack)" strokeWidth="1.5" strokeLinecap="round" />}
        {eyes?.map(([x, y]) => <ellipse key={x} cx={x} cy={y} rx="1.2" ry="1.7" fill="var(--color-on-jack)" />)}
      </g>
    </svg>
  );
}

/** The chosen colour, and black or white on top of it, whichever is easier to read. */
export function jackColours(settings?: Settings) {
  const colour = settings?.pointer_colour ?? "#ff7a1a";
  return { "--color-jack": colour, "--color-on-jack": readableOn(colour) } as React.CSSProperties;
}
