import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const stylesheet = readFileSync(new URL("../ui/src/styles.css", import.meta.url), "utf8");

function variablesFor(selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const rule = stylesheet.match(new RegExp(`${escaped}\\s*\\{([^}]*)\\}`));
  assert.ok(rule, `Missing palette: ${selector}`);
  return Object.fromEntries(
    [...rule[1].matchAll(/(--[\w-]+):\s*([^;]+);/g)].map(([, name, value]) => [name, value.trim()]),
  );
}

function luminance(hex) {
  assert.match(hex, /^#[\da-f]{6}$/i);
  const [red, green, blue] = hex.slice(1).match(/.{2}/g).map((part) => {
    const channel = Number.parseInt(part, 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return red * 0.2126 + green * 0.7152 + blue * 0.0722;
}

function contrast(foreground, background) {
  const first = luminance(foreground);
  const second = luminance(background);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
}

const CHROMATIC_THEMES = ["red", "orange", "yellow", "green", "cyan", "blue", "purple", "magenta"];
const SURFACES = ["--bg", "--rail", "--surface", "--surface-raised", "--surface-muted"];
const TEXT_TOKENS = ["--text", "--text-bright", "--muted", "--muted-2", "--positive", "--warning", "--negative", "--info", "--pink"];

test("interface captions are at least 12px and body text is at least 14px", () => {
  const fonts = variablesFor(":root");
  assert.ok(Number.parseFloat(fonts["--font-caption"]) >= 12);
  assert.ok(Number.parseFloat(fonts["--font-small"]) >= 13);
  assert.ok(Number.parseFloat(fonts["--font-body"]) >= 14);
});

test("all Flexoki light and dark full-frontend palettes meet AA contrast on every surface", () => {
  for (const mode of ["light", "dark"]) {
    const base = variablesFor(`#app[data-theme="${mode}"]`);
    const palettes = [
      ["paper", base],
      ...CHROMATIC_THEMES.map((id) => [id, { ...base, ...variablesFor(`#app[data-theme="${mode}"][data-accent="${id}"]`) }]),
    ];

    for (const [themeId, palette] of palettes) {
      for (const surface of SURFACES) {
        for (const text of TEXT_TOKENS) {
          const ratio = contrast(palette[text], palette[surface]);
          assert.ok(ratio >= 4.5, `${mode}/${themeId} ${text} on ${surface}: ${ratio.toFixed(2)}:1`);
        }
      }
      assert.ok(
        contrast(palette["--accent"], palette["--accent-soft"]) >= 4.5,
        `${mode}/${themeId} selected item text`,
      );
      assert.ok(
        contrast(palette["--accent-fg"], palette["--accent"]) >= 4.5,
        `${mode}/${themeId} primary button text`,
      );
    }
  }
});

test("chromatic themes transform full-frontend surfaces rather than only buttons", () => {
  for (const mode of ["light", "dark"]) {
    const base = variablesFor(`#app[data-theme="${mode}"]`);
    for (const id of CHROMATIC_THEMES) {
      const override = variablesFor(`#app[data-theme="${mode}"][data-accent="${id}"]`);
      for (const token of ["--bg", "--rail", "--surface", "--surface-raised", "--line", "--accent"]) {
        assert.ok(override[token], `${mode}/${id} missing ${token}`);
        assert.notEqual(override[token], base[token], `${mode}/${id} ${token} should differ from base`);
      }
    }
  }
});
