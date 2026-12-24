// Decides what spoken words mean. During a lesson, short phrases steer it.
export type Nudge = "next" | "wrong" | "pause" | "end";

const PHRASES: [Nudge, RegExp][] = [
  ["end", /^(stop|end|cancel|quit|never ?mind)( (the )?(lesson|it))?$/],
  ["pause", /^(pause|wait|hold on|one (second|moment|sec))$/],
  ["wrong", /^(that'?s |that is |it'?s )?(wrong|not (right|it|working|there)|incorrect)$|^(it |that )?did(n'?t| not) work$|^look again$|^(no|not yet|no,? not yet|nope)$/],
  ["next", /^(yes|yeah|yep|perfect|next( step)?|done|i('?ve| have)? ?(did|done) (it|that)|i'?m done|ok(ay)?( done| next)?|continue|resume|go on|carry on|got it|what'?s next|then what)$/],
];

export function understand(words: string, inLesson: boolean): { nudge: Nudge } | { goal: string } {
  const goal = words.replace(/^\s*(hey|hi|ok|okay)[, ]+jack[,.!? ]*/i, "").trim();
  const plain = goal.toLowerCase().replace(/’/g, "'").replace(/[^a-z' ]/g, " ").replace(/ +/g, " ").trim();
  const found = inLesson && PHRASES.find(([, phrase]) => phrase.test(plain));
  return found ? { nudge: found[0] } : { goal };
}
