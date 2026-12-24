// A spring with no bounce: it moves quickly, then settles softly. Changing the
// target halfway keeps the current speed, so motion never jumps.
export type Spring = { at: number; to: number; speed: number; response: number };

export const spring = (at: number, response: number): Spring => ({ at, to: at, speed: 0, response });

export function advance(s: Spring, seconds: number) {
  const pull = (2 * Math.PI) / s.response;
  // The exact solution, so a slow frame can't make it overshoot.
  const offset = s.at - s.to;
  const push = s.speed + pull * offset;
  const fade = Math.exp(-pull * seconds);
  s.at = s.to + (offset + push * seconds) * fade;
  s.speed = (s.speed - pull * push * seconds) * fade;
}

export const settled = (s: Spring) => Math.abs(s.at - s.to) < 0.3 && Math.abs(s.speed) < 3;
