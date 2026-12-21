export type ThemeMode = "system" | "dark" | "light";

export type PresetTheme = {
  readonly id: string;
  readonly label: string;
  readonly hex: string;
  readonly lightBg: string;
  readonly darkBg: string;
  readonly lightSwatches: readonly [string, string, string];
  readonly darkSwatches: readonly [string, string, string];
};

const FLEXOKI_PAPER: [number, number, number] = [255, 252, 240]; // #FFFCF0
const FLEXOKI_WHITE: [number, number, number] = [255, 255, 255]; // #FFFFFF
const FLEXOKI_BLACK: [number, number, number] = [16, 15, 15];    // #100F0F

export const PRESET_ACCENTS: readonly PresetTheme[] = [
  {
    id: "paper",
    label: "暖纸墨",
    hex: "#6f6e69",
    lightBg: "#fffcf0",
    darkBg: "#100f0f",
    lightSwatches: ["#fffcf0", "#f0ede1", "#282726"],
    darkSwatches: ["#100f0f", "#1c1b1a", "#cecdc3"],
  },
  {
    id: "red",
    label: "朱砂红",
    hex: "#af3029",
    lightBg: "#af3029",
    darkBg: "#3e1715",
    lightSwatches: ["#af3029", "#962822", "#fffcf0"],
    darkSwatches: ["#3e1715", "#4e1a17", "#f09687"],
  },
  {
    id: "orange",
    label: "暖铜橙",
    hex: "#b54e14",
    lightBg: "#b54e14",
    darkBg: "#40200d",
    lightSwatches: ["#b54e14", "#9b4210", "#fffcf0"],
    darkSwatches: ["#40200d", "#51260d", "#f2aa77"],
  },
  {
    id: "yellow",
    label: "暖赭黄",
    hex: "#c59812",
    lightBg: "#c59812",
    darkBg: "#3a2d04",
    lightSwatches: ["#c59812", "#d2a724", "#100f0f"],
    darkSwatches: ["#3a2d04", "#493803", "#eacb6c"],
  },
  {
    id: "green",
    label: "苍松绿",
    hex: "#536907",
    lightBg: "#536907",
    darkBg: "#252d09",
    lightSwatches: ["#536907", "#445706", "#fffcf0"],
    darkSwatches: ["#252d09", "#2d3808", "#bac57e"],
  },
  {
    id: "cyan",
    label: "青瓷青",
    hex: "#217a72",
    lightBg: "#217a72",
    darkBg: "#122f2c",
    lightSwatches: ["#217a72", "#1b6760", "#fffcf0"],
    darkSwatches: ["#122f2c", "#133a36", "#7fccbc"],
  },
  {
    id: "blue",
    label: "靛青蓝",
    hex: "#205ea6",
    lightBg: "#205ea6",
    darkBg: "#12253b",
    lightSwatches: ["#205ea6", "#1a4f8c", "#fffcf0"],
    darkSwatches: ["#12253b", "#132c4a", "#81b1d0"],
  },
  {
    id: "purple",
    label: "紫藤紫",
    hex: "#5e409d",
    lightBg: "#5e409d",
    darkBg: "#261c39",
    lightSwatches: ["#5e409d", "#4f3685", "#fffcf0"],
    darkSwatches: ["#261c39", "#2d2147", "#ac9fd2"],
  },
  {
    id: "magenta",
    label: "绯梅粉",
    hex: "#a02f6f",
    lightBg: "#a02f6f",
    darkBg: "#39172b",
    lightSwatches: ["#a02f6f", "#87285e", "#fffcf0"],
    darkSwatches: ["#39172b", "#481a34", "#e88db1"],
  },
] as const;

const LEGACY_ACCENT_ALIASES: Record<string, string> = {
  mint: "cyan",
  gold: "yellow",
  rose: "magenta",
};

const CUSTOM_PALETTE_PROPS = [
  "--bg",
  "--rail",
  "--surface",
  "--surface-raised",
  "--surface-muted",
  "--line",
  "--line-soft",
  "--line-strong",
  "--text",
  "--text-bright",
  "--muted",
  "--muted-2",
  "--positive",
  "--win-bg",
  "--negative",
  "--loss-bg",
  "--warning",
  "--info",
  "--pink",
  "--bar-muted",
  "--accent",
  "--accent-strong",
  "--accent-soft",
  "--accent-wash",
  "--accent-fg",
] as const;

export function isPresetAccent(value: string): boolean {
  const mapped = LEGACY_ACCENT_ALIASES[value] ?? value;
  return PRESET_ACCENTS.some((item) => item.id === mapped);
}

export function isHexColor(value: string): boolean {
  return /^#[0-9a-fA-F]{6}$/.test(value);
}

export function normalizeAccent(value: string): string {
  if (isHexColor(value)) return value.toLowerCase();
  const mapped = LEGACY_ACCENT_ALIASES[value] ?? value;
  if (PRESET_ACCENTS.some((item) => item.id === mapped)) return mapped;
  return PRESET_ACCENTS[0].id;
}

export function resolveTheme(mode: ThemeMode): "dark" | "light" {
  if (mode === "dark" || mode === "light") return mode;
  return window.matchMedia?.("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function hexToRgb(hex: string): [number, number, number] {
  return [
    Number.parseInt(hex.slice(1, 3), 16),
    Number.parseInt(hex.slice(3, 5), 16),
    Number.parseInt(hex.slice(5, 7), 16),
  ];
}

function rgbToHex(r: number, g: number, b: number): string {
  const clamp = (n: number) => Math.max(0, Math.min(255, Math.round(n))).toString(16).padStart(2, "0");
  return `#${clamp(r)}${clamp(g)}${clamp(b)}`;
}

function mixRgb(a: [number, number, number], b: [number, number, number], ratio: number): [number, number, number] {
  return [
    a[0] + (b[0] - a[0]) * ratio,
    a[1] + (b[1] - a[1]) * ratio,
    a[2] + (b[2] - a[2]) * ratio,
  ];
}

function relativeLuminance([r, g, b]: [number, number, number]): number {
  const toLinear = (c: number) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b);
}

function contrastRatio(a: [number, number, number], b: [number, number, number]): number {
  const l1 = relativeLuminance(a);
  const l2 = relativeLuminance(b);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

function ensureContrast(
  fg: [number, number, number],
  surfaces: readonly [number, number, number][],
  target: number,
  toward: [number, number, number],
): [number, number, number] {
  let cur = fg;
  for (let i = 0; i < 40; i += 1) {
    if (surfaces.every((bg) => contrastRatio(cur, bg) >= target)) return cur;
    cur = mixRgb(cur, toward, 0.08);
  }
  return cur;
}

function rgba(rgb: [number, number, number], alpha: number): string {
  return `rgba(${Math.round(rgb[0])}, ${Math.round(rgb[1])}, ${Math.round(rgb[2])}, ${alpha})`;
}

function deriveCustomPalette(baseHex: string, resolved: "dark" | "light"): Record<(typeof CUSTOM_PALETTE_PROPS)[number], string> {
  const hue = hexToRgb(baseHex);

  if (resolved === "dark") {
    const bg = mixRgb(FLEXOKI_BLACK, hue, 0.34);
    const rail = mixRgb(FLEXOKI_BLACK, hue, 0.26);
    const surface = mixRgb(FLEXOKI_BLACK, hue, 0.44);
    const raised = mixRgb(FLEXOKI_BLACK, hue, 0.54);
    const mutedBg = mixRgb(FLEXOKI_BLACK, hue, 0.39);
    const surfaces = [bg, rail, surface, raised, mutedBg];
    const text = mixRgb(FLEXOKI_PAPER, hue, 0.08);
    const muted = ensureContrast(mixRgb(FLEXOKI_PAPER, hue, 0.24), surfaces, 5.0, FLEXOKI_PAPER);
    const muted2 = ensureContrast(mixRgb(FLEXOKI_PAPER, hue, 0.34), surfaces, 4.6, FLEXOKI_PAPER);
    const accSoft = mixRgb(FLEXOKI_BLACK, hue, 0.64);
    const acc = ensureContrast(mixRgb(hue, FLEXOKI_PAPER, 0.56), [accSoft, ...surfaces], 4.6, FLEXOKI_PAPER);
    const accStrong = ensureContrast(mixRgb(acc, FLEXOKI_PAPER, 0.25), [accSoft, ...surfaces], 5.5, FLEXOKI_PAPER);

    return {
      "--bg": rgbToHex(...bg),
      "--rail": rgbToHex(...rail),
      "--surface": rgbToHex(...surface),
      "--surface-raised": rgbToHex(...raised),
      "--surface-muted": rgbToHex(...mutedBg),
      "--line": "rgba(255, 252, 240, 0.12)",
      "--line-soft": "rgba(255, 252, 240, 0.07)",
      "--line-strong": "rgba(255, 252, 240, 0.22)",
      "--text": rgbToHex(...text),
      "--text-bright": "#fffcf0",
      "--muted": rgbToHex(...muted),
      "--muted-2": rgbToHex(...muted2),
      "--positive": rgbToHex(...ensureContrast([135, 211, 195], surfaces, 4.6, FLEXOKI_PAPER)),
      "--win-bg": "rgba(135, 211, 195, 0.16)",
      "--negative": rgbToHex(...ensureContrast([248, 154, 138], surfaces, 4.6, FLEXOKI_PAPER)),
      "--loss-bg": "rgba(16, 15, 15, 0.30)",
      "--warning": rgbToHex(...ensureContrast([236, 203, 96], surfaces, 4.6, FLEXOKI_PAPER)),
      "--info": rgbToHex(...ensureContrast([146, 191, 219], surfaces, 4.6, FLEXOKI_PAPER)),
      "--pink": rgbToHex(...ensureContrast([244, 164, 194], surfaces, 4.6, FLEXOKI_PAPER)),
      "--bar-muted": "rgba(255, 252, 240, 0.13)",
      "--accent": rgbToHex(...acc),
      "--accent-strong": rgbToHex(...accStrong),
      "--accent-soft": rgbToHex(...accSoft),
      "--accent-wash": rgba(acc, 0.2),
      "--accent-fg": "#100f0f",
    };
  }

  // Standard immersive ink card directly driven by the user's chosen color
  const useDarkInk = contrastRatio(FLEXOKI_BLACK, hue) >= contrastRatio(FLEXOKI_PAPER, hue);
  let bg = hue;
  if (useDarkInk) {
    // Ensure black ink has >= 5.2:1 contrast on bg
    bg = ensureContrast(hue, [FLEXOKI_BLACK], 5.2, FLEXOKI_PAPER);
    const rail = mixRgb(bg, FLEXOKI_BLACK, 0.07);
    const surface = mixRgb(bg, FLEXOKI_PAPER, 0.14);
    const raised = mixRgb(bg, FLEXOKI_PAPER, 0.26);
    const mutedBg = mixRgb(bg, FLEXOKI_BLACK, 0.04);
    const surfaces = [bg, rail, surface, raised, mutedBg];
    const muted = ensureContrast(mixRgb(FLEXOKI_BLACK, bg, 0.2), surfaces, 5.2, FLEXOKI_BLACK);
    const muted2 = ensureContrast(mixRgb(FLEXOKI_BLACK, bg, 0.28), surfaces, 4.6, FLEXOKI_BLACK);
    const accSoft = mixRgb(bg, FLEXOKI_PAPER, 0.34);

    return {
      "--bg": rgbToHex(...bg),
      "--rail": rgbToHex(...rail),
      "--surface": rgbToHex(...surface),
      "--surface-raised": rgbToHex(...raised),
      "--surface-muted": rgbToHex(...mutedBg),
      "--line": "rgba(16, 15, 15, 0.14)",
      "--line-soft": "rgba(16, 15, 15, 0.08)",
      "--line-strong": "rgba(16, 15, 15, 0.26)",
      "--text": "#100f0f",
      "--text-bright": "#100f0f",
      "--muted": rgbToHex(...muted),
      "--muted-2": rgbToHex(...muted2),
      "--positive": rgbToHex(...ensureContrast([12, 61, 56], surfaces, 4.7, FLEXOKI_BLACK)),
      "--win-bg": "rgba(12, 61, 56, 0.14)",
      "--negative": rgbToHex(...ensureContrast([82, 19, 16], surfaces, 4.7, FLEXOKI_BLACK)),
      "--loss-bg": "rgba(82, 19, 16, 0.14)",
      "--warning": rgbToHex(...ensureContrast([58, 32, 0], surfaces, 4.7, FLEXOKI_BLACK)),
      "--info": rgbToHex(...ensureContrast([15, 43, 77], surfaces, 4.7, FLEXOKI_BLACK)),
      "--pink": rgbToHex(...ensureContrast([77, 18, 52], surfaces, 4.7, FLEXOKI_BLACK)),
      "--bar-muted": "rgba(16, 15, 15, 0.14)",
      "--accent": "#100f0f",
      "--accent-strong": "#282726",
      "--accent-soft": rgbToHex(...accSoft),
      "--accent-wash": "rgba(16, 15, 15, 0.14)",
      "--accent-fg": rgbToHex(...mixRgb(bg, FLEXOKI_PAPER, 0.72)),
    };
  }

  // White paper ink on deep/mid-dark custom color card
  bg = ensureContrast(hue, [FLEXOKI_PAPER], 5.0, FLEXOKI_BLACK);
  const rail = mixRgb(bg, FLEXOKI_BLACK, 0.11);
  const surface = mixRgb(bg, FLEXOKI_BLACK, 0.15);
  const raised = mixRgb(bg, FLEXOKI_BLACK, 0.24);
  const mutedBg = mixRgb(bg, FLEXOKI_BLACK, 0.09);
  const accSoft = mixRgb(bg, FLEXOKI_BLACK, 0.3);
  const surfaces = [bg, rail, surface, raised, mutedBg];
  const muted = ensureContrast(mixRgb(FLEXOKI_PAPER, bg, 0.12), surfaces, 4.7, FLEXOKI_PAPER);
  const muted2 = ensureContrast(mixRgb(FLEXOKI_PAPER, bg, 0.18), surfaces, 4.55, FLEXOKI_PAPER);
  const accFg = ensureContrast(mixRgb(bg, FLEXOKI_BLACK, 0.18), [FLEXOKI_PAPER], 5.2, FLEXOKI_BLACK);

  return {
    "--bg": rgbToHex(...bg),
    "--rail": rgbToHex(...rail),
    "--surface": rgbToHex(...surface),
    "--surface-raised": rgbToHex(...raised),
    "--surface-muted": rgbToHex(...mutedBg),
    "--line": "rgba(255, 252, 240, 0.14)",
    "--line-soft": "rgba(255, 252, 240, 0.085)",
    "--line-strong": "rgba(255, 252, 240, 0.26)",
    "--text": "#fffcf0",
    "--text-bright": rgbToHex(...FLEXOKI_WHITE),
    "--muted": rgbToHex(...muted),
    "--muted-2": rgbToHex(...muted2),
    "--positive": rgbToHex(...ensureContrast([207, 242, 228], surfaces, 4.6, FLEXOKI_PAPER)),
    "--win-bg": "rgba(207, 242, 228, 0.16)",
    "--negative": rgbToHex(...ensureContrast([255, 225, 213], surfaces, 4.6, FLEXOKI_PAPER)),
    "--loss-bg": "rgba(16, 15, 15, 0.24)",
    "--warning": rgbToHex(...ensureContrast([252, 235, 178], surfaces, 4.6, FLEXOKI_PAPER)),
    "--info": rgbToHex(...ensureContrast([213, 234, 247], surfaces, 4.6, FLEXOKI_PAPER)),
    "--pink": rgbToHex(...ensureContrast([255, 219, 231], surfaces, 4.6, FLEXOKI_PAPER)),
    "--bar-muted": "rgba(255, 252, 240, 0.16)",
    "--accent": "#fffcf0",
    "--accent-strong": "#ffffff",
    "--accent-soft": rgbToHex(...accSoft),
    "--accent-wash": "rgba(255, 252, 240, 0.18)",
    "--accent-fg": rgbToHex(...accFg),
  };
}

export function currentAccentHex(accent: string): string {
  const normalized = normalizeAccent(accent);
  if (isHexColor(normalized)) return normalized;
  return PRESET_ACCENTS.find((item) => item.id === normalized)?.hex ?? PRESET_ACCENTS[0].hex;
}

export function resolveThemeBg(resolved: "dark" | "light", accent: string): string {
  const normalized = normalizeAccent(accent);
  const preset = PRESET_ACCENTS.find((item) => item.id === normalized);
  if (preset) return resolved === "dark" ? preset.darkBg : preset.lightBg;
  return deriveCustomPalette(normalized, resolved)["--bg"];
}

export function applyThemeAndAccent(root: HTMLElement, mode: ThemeMode, accent: string): "dark" | "light" {
  const resolved = resolveTheme(mode);
  const normalized = normalizeAccent(accent);
  const docRoot = root.ownerDocument?.documentElement;

  root.dataset.theme = resolved;
  root.dataset.themeMode = mode;
  if (docRoot && docRoot !== root) {
    docRoot.dataset.theme = resolved;
    docRoot.dataset.themeMode = mode;
  }

  if (PRESET_ACCENTS.some((item) => item.id === normalized)) {
    root.dataset.accent = normalized;
    if (docRoot && docRoot !== root) {
      docRoot.dataset.accent = normalized;
    }
    for (const prop of CUSTOM_PALETTE_PROPS) {
      root.style.removeProperty(prop);
    }
    const bg = resolveThemeBg(resolved, normalized);
    if (docRoot) docRoot.style.setProperty("--bg", bg);
    return resolved;
  }

  const palette = deriveCustomPalette(normalized, resolved);
  root.dataset.accent = "custom";
  if (docRoot && docRoot !== root) {
    docRoot.dataset.accent = "custom";
    docRoot.style.setProperty("--bg", palette["--bg"]);
  }
  for (const prop of CUSTOM_PALETTE_PROPS) {
    root.style.setProperty(prop, palette[prop]);
  }
  return resolved;
}

export function watchSystemTheme(onChange: () => void): () => void {
  const media = window.matchMedia?.("(prefers-color-scheme: dark)");
  if (!media) return () => {};
  const handler = () => onChange();
  media.addEventListener("change", handler);
  return () => media.removeEventListener("change", handler);
}
