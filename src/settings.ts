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

export interface AppSettings {
  outputFont: string;
  outputFontSize: number;
  editorFontSize: number;
  showSubstituted: boolean;
}

export const DEFAULT_SETTINGS: AppSettings = {
  outputFont: FONT_OPTIONS[0].value,
  outputFontSize: 17,
  editorFontSize: 14,
  showSubstituted: true,
};

const STORAGE_KEY = "mathmark.settings";

export function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    const parsed = JSON.parse(raw) as Partial<AppSettings>;
    return {
      outputFont:
        typeof parsed.outputFont === "string"
          ? parsed.outputFont
          : DEFAULT_SETTINGS.outputFont,
      outputFontSize:
        typeof parsed.outputFontSize === "number"
          ? Math.min(28, Math.max(11, parsed.outputFontSize))
          : DEFAULT_SETTINGS.outputFontSize,
      editorFontSize:
        typeof parsed.editorFontSize === "number"
          ? Math.min(24, Math.max(10, parsed.editorFontSize))
          : DEFAULT_SETTINGS.editorFontSize,
      showSubstituted:
        typeof parsed.showSubstituted === "boolean"
          ? parsed.showSubstituted
          : DEFAULT_SETTINGS.showSubstituted,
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
