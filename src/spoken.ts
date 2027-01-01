// Decides what spoken words mean. During a lesson, short phrases steer it.
export type Nudge = "next" | "wrong" | "pause" | "end" | "back";

const PHRASES: [Nudge, RegExp][] = [
  ["end", /^(stop|end|cancel|quit|never ?mind)( (the )?(lesson|it))?$/],
  ["back", /^((go |one step )?back( one step| a step)?|(the )?(previous|last)( step)?( again)?|(that was |you'?re (going )?)?too fast|slow down|again|repeat( that)?)$/],
  ["pause", /^(pause|wait|hold on|one (second|moment|sec))$/],
  ["wrong", /^(that'?s |that is |it'?s )?(wrong|not (right|it|working|there)|incorrect)$|^(it |that )?did(n'?t| not) work$|^look again$|^(no|not yet|no,? not yet|nope)$/],
  ["next", /^(yes|yeah|yep|perfect|next( step)?|done|start( it| now)?|begin|let'?s (go|start|begin|do it)|go( ahead)?|yes( please)?,? (start|go ahead)|(no,? )?(that'?s|that is) (all|it|everything)|sounds good|i('?ve| have)? ?(did|done) (it|that)|i'?m done|ok(ay)?( done| next)?|continue|resume|go on|carry on|got it|what'?s next|then what)$/],
];

export function understand(words: string, inLesson: boolean): { nudge: Nudge } | { goal: string } {
  const goal = withoutName(words);
  const plain = goal.toLowerCase().replace(/’/g, "'").replace(/[^a-z' ]/g, " ").replace(/ +/g, " ").trim();
  const found = inLesson && PHRASES.find(([, phrase]) => phrase.test(plain));
  return found ? { nudge: found[0] } : { goal };
}

/** Something added before Jack began belongs to the same wish. */
export function together(wish: string, more: string): string {
  const before = wish.trim().replace(/[.,!?;]+$/, "");
  return before ? `${before}. ${more.charAt(0).toUpperCase()}${more.slice(1)}` : more;
}

/** "And make it blue", said after an answer, is about what they asked before. */
export function goesOn(words: string): boolean {
  return /^(and|but|also|or|because|so|with|without|plus|i mean|like|what about|how about)\b/i.test(withoutName(words));
}

/** "Hey Jack, add a title" is about the title. */
export function withoutName(words: string): string {
  return words.replace(/^\s*(hey|hi|ok|okay)[, ]+jack[,.!? ]*/i, "").trim();
}
