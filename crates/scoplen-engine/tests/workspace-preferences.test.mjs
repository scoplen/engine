// SPDX-License-Identifier: Apache-2.0
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

const html = readFileSync(new URL("../assets/workspace.html", import.meta.url), "utf8");
const script = readFileSync(new URL("../assets/workspace-preferences.js", import.meta.url), "utf8");

function open(storage) {
  const window = {};
  runInNewContext(script, { window, localStorage: storage });
  return (args) => structuredClone(window.scoplenPreferences(args));
}

function device(initial = {}) {
  const data = new Map(Object.entries(initial));
  const storage = {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => data.set(key, String(value)),
  };
  return { data, preferences: open(storage), reopen: () => open(storage) };
}

const custom = {
  background: "#000000",
  foreground: "#ffffff",
  cursor: "#ABC123",
  selection: "#333333",
  ansi: Array(16).fill("#aa3333"),
};

test("the private page loads only the embedded preference adapter", () => {
  assert.deepEqual(html.match(/<script\b[^>]*>/g), ['<script src="./workspace-preferences.js">']);
  const { data, preferences } = device();
  const { choices, ...current } = preferences({}).result;
  assert.deepEqual(current, {
    language: "system",
    theme: "paper",
    scheme: "system",
    terminalScheme: "app",
    custom: null,
  });
  assert.equal(data.size, 0);
  assert.deepEqual(choices.language, ["system", "en", "zh-Hans"]);
  assert.deepEqual(choices.scheme, ["system", "light", "dark"]);
  assert.deepEqual(
    choices.theme.map(({ id }) => id),
    ["paper", "brutal", "sakura", "midnight", "phosphor"],
  );
  assert.equal(new Set(choices.terminalScheme).size, 21);
  for (const terminalScheme of choices.terminalScheme) {
    assert.equal(preferences({ terminalScheme }).result.terminalScheme, terminalScheme);
  }
});

test("desktop values and a custom palette survive preset changes and a fresh page", () => {
  const { data, preferences, reopen } = device({
    "scoplen.language": "en",
    "scoplen.appearance": JSON.stringify({ theme: "sakura", scheme: "dark" }),
  });
  assert.equal(preferences({}).result.language, "en");
  assert.equal(preferences({ scheme: "light" }).result.theme, "sakura");
  assert.equal(preferences({ theme: "brutal" }).result.scheme, "light");
  preferences({ language: "zh-Hans" });
  preferences({ custom });
  preferences({ terminalScheme: "nord" });
  assert.equal(data.get("scoplen.language"), "zh-Hans");
  assert.deepEqual(JSON.parse(data.get("scoplen.appearance")), { theme: "brutal", scheme: "light" });
  assert.deepEqual(JSON.parse(data.get("scoplen.terminal-colors")), { scheme: "nord", custom });
  const restored = reopen()({ terminalScheme: "custom" }).result;
  assert.equal(restored.terminalScheme, "custom");
  assert.deepEqual(restored.custom, custom);
});

test("rejects unknown fields, multiple edits, and malformed palettes before writing", () => {
  const { data, preferences } = device();
  for (const args of [
    null,
    [],
    { key: "other" },
    { "scoplen.language": "en" },
    { theme: "other" },
    { scheme: ["light"] },
    { language: "en", scheme: "light" },
    { terminalScheme: "custom" },
    { custom: { ansi: [] } },
    { custom: { ...custom, ansi: custom.ansi.slice(1) } },
    { custom: { ...custom, extra: true } },
    { custom: { ...custom, background: "transparent" } },
    { custom: { ...custom, ansi: [...custom.ansi.slice(1), "#fff"] } },
  ]) {
    assert.deepEqual(preferences(args), { error: "invalidArguments" });
  }
  assert.equal(data.size, 0);
});

test("malformed data falls back without overwriting it and blocked writes report failure", () => {
  const { data, preferences } = device({
    "scoplen.language": "unknown",
    "scoplen.appearance": "{",
    "scoplen.terminal-colors": JSON.stringify({ scheme: "custom", custom: { ansi: [] } }),
  });
  const { language, theme, scheme, terminalScheme, custom } = preferences({}).result;
  assert.deepEqual([language, theme, scheme, terminalScheme, custom], ["system", "paper", "system", "app", null]);
  assert.equal(data.get("scoplen.appearance"), "{");
  const blocked = open({
    setItem() {
      throw new Error("storage denied");
    },
  });
  assert.deepEqual(blocked({ language: "en" }), { error: "storageUnavailable" });
});
