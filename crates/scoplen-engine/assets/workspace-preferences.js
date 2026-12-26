// SPDX-License-Identifier: Apache-2.0
// The private workspace page shares just these device preferences with the desktop.
(() => {
  "use strict";

  const languageKey = "scoplen.language";
  const appearanceKey = "scoplen.appearance";
  const terminalKey = "scoplen.terminal-colors";
  const choices = {
    language: ["system", "en", "zh-Hans"],
    theme: [
      { id: "paper", schemes: ["light", "dark"] },
      { id: "brutal", schemes: ["light", "dark"] },
      { id: "sakura", schemes: ["light", "dark"] },
      { id: "midnight", schemes: ["dark"] },
      { id: "phosphor", schemes: ["dark"] },
    ],
    scheme: ["system", "light", "dark"],
    terminalScheme: [
      "app",
      "paperLight",
      "scoplenNight",
      "solarizedLight",
      "solarizedDark",
      "oneLight",
      "oneDark",
      "githubLight",
      "githubDark",
      "catppuccinLatte",
      "catppuccinMocha",
      "gruvboxLight",
      "gruvboxDark",
      "rosePineDawn",
      "rosePine",
      "ayuLight",
      "tokyoNight",
      "dracula",
      "nord",
      "monokai",
      "everforest",
    ],
  };

  function isTheme(value) {
    return choices.theme.some(({ id }) => id === value);
  }

  function isPalette(value) {
    const hex = (color) => typeof color === "string" && /^#[0-9a-f]{6}$/i.test(color);
    return (
      value !== null &&
      typeof value === "object" &&
      Object.keys(value).length === 5 &&
      ["background", "foreground", "cursor", "selection"].every((field) => hex(value[field])) &&
      Array.isArray(value.ansi) &&
      value.ansi.length === 16 &&
      value.ansi.every(hex)
    );
  }

  function readObject(key) {
    const raw = localStorage.getItem(key);
    try {
      return JSON.parse(raw);
    } catch {
      return null;
    }
  }

  function readAppearance() {
    const stored = readObject(appearanceKey);
    return {
      theme: isTheme(stored?.theme) ? stored.theme : "paper",
      scheme: choices.scheme.includes(stored?.scheme) ? stored.scheme : "system",
    };
  }

  function readTerminal() {
    const stored = readObject(terminalKey);
    const custom = isPalette(stored?.custom) ? stored.custom : null;
    const valid = choices.terminalScheme.includes(stored?.scheme) || (stored?.scheme === "custom" && custom);
    return { scheme: valid ? stored.scheme : "app", custom };
  }

  function preferences(args) {
    const invalid = { error: "invalidArguments" };
    if (!args || typeof args !== "object" || Array.isArray(args)) return invalid;
    const entries = Object.entries(args);
    if (entries.length > 1) return invalid;
    try {
      for (const [key, value] of entries) {
        if (key === "language" && choices.language.includes(value)) {
          localStorage.setItem(languageKey, value);
        } else if ((key === "theme" && isTheme(value)) || (key === "scheme" && choices.scheme.includes(value))) {
          localStorage.setItem(appearanceKey, JSON.stringify({ ...readAppearance(), [key]: value }));
        } else if (key === "terminalScheme") {
          const terminal = readTerminal();
          if (!choices.terminalScheme.includes(value) && !(value === "custom" && terminal.custom)) return invalid;
          localStorage.setItem(terminalKey, JSON.stringify({ ...terminal, scheme: value }));
        } else if (key === "custom" && isPalette(value)) {
          localStorage.setItem(terminalKey, JSON.stringify({ scheme: "custom", custom: value }));
        } else {
          return invalid;
        }
      }
      const language = localStorage.getItem(languageKey);
      const terminal = readTerminal();
      return {
        result: {
          language: choices.language.includes(language) ? language : "system",
          ...readAppearance(),
          terminalScheme: terminal.scheme,
          custom: terminal.custom,
          choices,
        },
      };
    } catch {
      return { error: "storageUnavailable" };
    }
  }

  Object.defineProperty(window, "scoplenPreferences", { value: preferences });
})();
