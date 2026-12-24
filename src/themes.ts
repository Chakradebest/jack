import { getCurrentWindow } from "@tauri-apps/api/window";
import { mix, readable, readableOn } from "./colour";
import { wearGlass } from "./liquid";
import { SORTY_GROUPS } from "./sorty-themes";

/** A theme is three colours: the surface, the text on it, and the main button. Some have a fourth
 *  for the frame around the window. */
type Theme = [name: string, ground: string, ink: string, primary: string, frame?: string];
const OWN: Record<string, Theme> = {
  "liquid-dark": ["Liquid Glass", "#0b0e14", "#f6f8fc", "#0a6cff"],
  "liquid-light": ["Liquid Light", "#f4f6fa", "#10131a", "#0a6cff"],
  "sorty-glass-dark": ["Sorty Glass", "#1c2429", "#ebf5fc", "#6cc3ef"],
  "sorty-glass-light": ["Sorty Light", "#f4f9fd", "#141c20", "#046c93"],
  midnight: ["Midnight", "#0d1017", "#f2f4f8", "#0a6cff"],
  black: ["True black", "#000000", "#f5f5f5", "#2f7bff"],
  carbon: ["Carbon", "#141414", "#f3f3f3", "#ff6a13"],
  graphite: ["Graphite", "#1d1f23", "#eceef2", "#3b82f6"],
  nordic: ["Nordic", "#232a36", "#e8eef7", "#5b8def"],
  ocean: ["Ocean", "#06202b", "#e2f4f8", "#0891b2"],
  indigo: ["Indigo", "#14123a", "#ecebff", "#5b5bf0"],
  plum: ["Plum", "#1d1024", "#f6eafa", "#a03bd6"],
  wine: ["Wine", "#240a15", "#fae6ee", "#d0245f"],
  ember: ["Ember", "#210f0b", "#fbeae4", "#e0481f"],
  cocoa: ["Cocoa", "#211813", "#f6ece3", "#a85a22"],
  honey: ["Honey", "#1c1608", "#faf1d8", "#d99100"],
  moss: ["Moss", "#1a1d10", "#f1f4e0", "#7d9427"],
  forest: ["Forest", "#0d1f17", "#e6f4ea", "#1f9d61"],
  terminal: ["Terminal", "#050a06", "#c9f7d0", "#1c9b45"],
  snow: ["Snow", "#ffffff", "#14171f", "#0a6cff"],
  stone: ["Stone", "#ecebe8", "#1f1f1d", "#3c4a5e"],
  paper: ["Paper", "#f7f3ea", "#2a241b", "#b4531f"],
  sky: ["Sky", "#eef5fd", "#0f2036", "#1667d9"],
  mint: ["Mint", "#edf8f2", "#10291f", "#0e7a50"],
  blush: ["Blush", "#fdf0f3", "#33131e", "#c62a5c"],
  lilac: ["Lilac", "#f4f0fc", "#221738", "#6d3fd1"],
};
const isGlass = (id: string) => id.includes("liquid") || id.startsWith("sorty-glass");
const pick = (glass: boolean) => Object.fromEntries(Object.entries(OWN).filter(([id]) => isGlass(id) === glass));
/** The themes as Settings shows them. Sorty's come after Jack's own. */
export const GROUPS: { name: string; themes: Record<string, Theme> }[] = [
  { name: "Glass", themes: pick(true) },
  { name: "Jack’s own", themes: pick(false) },
  ...SORTY_GROUPS.map((g) => ({ name: `Sorty: ${g.name}`, themes: g.themes as Record<string, Theme> })),
];
export const THEMES: Record<string, Theme> = Object.assign({}, ...GROUPS.map((g) => g.themes));
export const themeOf = (name?: string) => THEMES[name ?? ""] ?? THEMES.midnight;
export const isLight = ([, ground]: Theme) => readableOn(ground) !== "#ffffff";

/** Every other colour of the app follows from the three. */
export function themeColours([, ground, ink, primary, frame = ground]: Theme) {
  const raised = mix(ground, ink, 0.055);
  const fit = (colour: string) => readable(colour, raised, ink);
  return {
    ground, ink, primary, raised,
    "on-primary": readableOn(primary),
    hover: mix(ground, ink, 0.12),
    line: mix(ground, ink, 0.13),
    // Quiet text also stands on the frame.
    soft: readable(readable(mix(ink, ground, 0.36), raised, ink), frame, ink),
    track: mix(ink, ground, 0.55),
    action: fit(primary),
    seeing: fit("#ff9d57"),
    thinking: fit("#6fb1ff"),
    stop: fit("#ff7a72"),
    bar: frame + "db",
    frame,
  };
}

export function wearTheme(name?: string) {
  const theme = themeOf(name);
  const { style } = document.documentElement;
  for (const [key, value] of Object.entries(themeColours(theme))) style.setProperty(`--color-${key}`, value);
  const kind = isLight(theme) ? "light" : "dark";
  style.colorScheme = kind;
  wearGlass(!name || !isGlass(name) ? null : name.startsWith("sorty") ? "sorty" : "jack");
  document.documentElement.toggleAttribute("data-light", kind === "light");
  // Windows' own frosted glass and title bar follow too.
  void getCurrentWindow().setTheme(kind);
}
