export interface FontOption {
  label: string;
  value: string;
}

export const FONT_OPTIONS: FontOption[] = [
  {
    label: "System UI (SF Pro)",
    value: '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", system-ui, sans-serif',
  },
  {
    label: "New York",
    value: '"New York", Georgia, serif',
  },
  {
    label: "Georgia",
    value: 'Georgia, "Times New Roman", serif',
  },
  {
    label: "Palatino",
    value: '"Palatino", "Palatino Linotype", "Book Antiqua", serif',
  },
  {
    label: "Times New Roman",
    value: '"Times New Roman", Times, serif',
  },
  {
    label: "Avenir Next",
    value: '"Avenir Next", "Helvetica Neue", Arial, sans-serif',
  },
  {
    label: "SF Mono",
    value: '"SF Mono", ui-monospace, Menlo, monospace',
  },
  {
    label: "Menlo",
    value: 'Menlo, Monaco, ui-monospace, monospace',
  },
];

export const EDITOR_FONT_OPTIONS: FontOption[] = [
  {
    label: "System Mono (SF Mono)",
    value: 'ui-monospace, "SF Mono", Menlo, Monaco, monospace',
  },
  {
    label: "Menlo / Monaco",
    value: 'Menlo, Monaco, ui-monospace, monospace',
  },
  {
    label: "System Sans",
    value: '-apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif',
  },
  {
    label: "Georgia",
    value: 'Georgia, "Times New Roman", serif',
  },
  {
    label: "New York",
    value: '"New York", Georgia, serif',
  },
];

export type PillStyle = "vivid" | "soft" | "outline";

export interface AppSettings {
  outputFont: string;
  outputFontSize: number;
  editorFontSize: number;
  editorFont: string;
  showSubstituted: boolean;
  theme: string;
  pillStyle: PillStyle;
  smoothCursor: boolean;
  splitRatio: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  outputFont: "-apple-system",
  outputFontSize: 17,
  editorFontSize: 14,
  editorFont: EDITOR_FONT_OPTIONS[0].value,
  showSubstituted: true,
  theme: "light",
  pillStyle: "vivid",
  smoothCursor: true,
  splitRatio: 0.5,
};

const STORAGE_KEY = "mathmark.settings";

function clamp(n: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, n));
}

export function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    const parsed = JSON.parse(raw) as Partial<AppSettings>;
    const theme = typeof parsed.theme === "string" ? parsed.theme : "light";
    const pillStyle: PillStyle =
      parsed.pillStyle === "soft" || parsed.pillStyle === "outline"
        ? parsed.pillStyle
        : "vivid";
    return {
      outputFont:
        typeof parsed.outputFont === "string"
          ? parsed.outputFont
          : DEFAULT_SETTINGS.outputFont,
      outputFontSize:
        typeof parsed.outputFontSize === "number"
          ? clamp(parsed.outputFontSize, 11, 28)
          : DEFAULT_SETTINGS.outputFontSize,
      editorFontSize:
        typeof parsed.editorFontSize === "number"
          ? clamp(parsed.editorFontSize, 10, 24)
          : DEFAULT_SETTINGS.editorFontSize,
      editorFont:
        typeof parsed.editorFont === "string"
          ? parsed.editorFont
          : DEFAULT_SETTINGS.editorFont,
      showSubstituted:
        typeof parsed.showSubstituted === "boolean"
          ? parsed.showSubstituted
          : DEFAULT_SETTINGS.showSubstituted,
      theme,
      pillStyle,
      smoothCursor:
        typeof parsed.smoothCursor === "boolean"
          ? parsed.smoothCursor
          : DEFAULT_SETTINGS.smoothCursor,
      splitRatio:
        typeof parsed.splitRatio === "number"
          ? clamp(parsed.splitRatio, 0.2, 0.8)
          : DEFAULT_SETTINGS.splitRatio,
    };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export function saveSettings(settings: AppSettings) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // Storage may be unavailable; settings still apply for the session.
  }
}

/** Turn a font family name into a valid CSS `font-family` value. */
export function fontCss(name: string): string {
  const t = name.trim();
  if (!t) return "system-ui, sans-serif";
  // Already a CSS stack (contains a comma) — use as-is.
  if (t.includes(",")) return t;
  // System/generic tokens do not need quoting.
  if (/^-|^system-|^(sans-serif|serif|monospace|cursive|fantasy)$/.test(t)) return t;
  return `"${t.replace(/"/g, "")}", system-ui, sans-serif`;
}
