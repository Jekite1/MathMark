export interface Projection {
  blocks: BlockItem[];
  diagnostics: Diagnostic[];
  pills: Pill[];
}

export type BlockItem =
  | { type: "heading"; level: number; text: string; align: string; start: number; end: number }
  | { type: "paragraph"; text: string; align: string; start: number; end: number }
  | {
      type: "definition";
      name: string;
      value: string;
      value_latex: string;
      formula: string | null;
      substituted: string | null;
      deps: string[];
      start: number;
      end: number;
    }
  | { type: "table"; table: TableItem }
  | { type: "plot"; svg: string };

export interface TableItem {
  layout: "hug" | "fill" | "fixed";
  align: "left" | "center" | "right" | "justify";
  start: number;
  end: number;
  columns: { name: string; unit: string | null; unit_latex: string | null }[];
  header_levels: HeaderGroup[][];
  rows: (string | null)[][];
  rows_latex: (string | null)[][];
  spans: ({ start: number; end: number; formula: boolean } | null)[][];
}

export interface HeaderGroup {
  label: string;
  start: number;
  end: number;
}

export interface Diagnostic {
  message: string;
  start: number;
  end: number;
}

export interface Pill {
  kind: string;
  start: number;
  end: number;
}
