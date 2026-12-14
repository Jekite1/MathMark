export interface FontOption {
  label: string;
  value: string;
}

export const FONT_OPTIONS: FontOption[] = [
  {
    label: "Math Serif (Cambria / STIX)",
    value:
      '"Cambria Math", "STIX Two Math", "Latin Modern Math", "Times New Roman", Georgia, serif',
  },
  {
    label: "Georgia",
    value: 'Georgia, "Times New Roman", serif',
  },
  {
    label: "Palatino",
    value: '"Palatino Linotype", Palatino, "Book Antiqua", serif',
  },
  {
    label: "System Sans",
    value:
      '-apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif',
  },
  {
    label: "Menlo (monospace)",
    value: 'Menlo, Monaco, "SF Mono", ui-monospace, monospace',
  },
  {
    label: "Charter",
    value: '"Charter", "Bitstream Charter", "Sitka Text", Cambria, serif',
  },
];

export const EDITOR_FONT_OPTIONS: FontOption[] = [
  {
    label: "System Mono",
    value: 'ui-monospace, "SF Mono", Menlo, Monaco, monospace',
  },
  {
    label: "Menlo / Monaco",
    value: 'Menlo, Monaco, "SF Mono", monospace',
  },
  {
    label: "JetBrains Mono (if installed)",
    value: '"JetBrains Mono", "Fira Code", ui-monospace, monospace',
  },
  {
    label: "System Sans",
    value: '-apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif',
  },
  {
    label: "Georgia",
    value: 'Georgia, "Times New Roman", serif',
  },
];

export type ThemeMode = "light" | "dark";
export type PillStyle = "vivid" | "soft" | "outline";

export interface AppSettings {
  outputFont: string;
  outputFontSize: number;
  editorFontSize: number;
  editorFont: string;
  showSubstituted: boolean;
  theme: ThemeMode;
  pillStyle: PillStyle;
  smoothCursor: boolean;
  splitRatio: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  outputFont: FONT_OPTIONS[0].value,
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
    const theme: ThemeMode = parsed.theme === "dark" ? "dark" : "light";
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
