/** Small colour sums: mixing, and how easy one colour is to read on another. */
const parts = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

export function mix(a: string, b: string, share: number) {
  const [x, y] = [parts(a), parts(b)];
  return "#" + x.map((v, i) => Math.round(v + (y[i] - v) * share).toString(16).padStart(2, "0")).join("");
}

function light(hex: string) {
  const [r, g, b] = parts(hex).map((v) => (v / 255 <= 0.04 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** 1 is invisible, 21 is black on white. Text needs 4.5. */
export function contrast(a: string, b: string) {
  const [low, high] = [light(a), light(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
}

/** Near black or white, whichever is easier to read on this colour. */
export const readableOn = (hex: string) => (contrast(hex, "#14100c") > contrast(hex, "#ffffff") ? "#14100c" : "#ffffff");

/** The same colour, moved towards the text colour only as far as reading needs. */
export function readable(hex: string, on: string, ink: string) {
  for (let share = 0; share < 1; share += 0.05) {
    const tried = mix(hex, ink, share);
    if (contrast(tried, on) >= 4.6) return tried;
  }
  return ink;
}
