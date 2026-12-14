export interface Projection {
  blocks: BlockItem[];
  diagnostics: Diagnostic[];
  pills: Pill[];
}

export type BlockItem =
  | { type: "heading"; level: number; text: string }
  | { type: "paragraph"; text: string }
  | {
      type: "definition";
      name: string;
      value: string;
      value_html: string;
      formula: string | null;
      substituted: string | null;
      deps: string[];
      start: number;
      end: number;
    }
  | { type: "table"; table: TableItem }
  | { type: "plot"; svg: string };

export interface TableItem {
  columns: { name: string; unit: string | null }[];
  header_levels: HeaderGroup[][];
  rows: (string | null)[][];
  rows_html: (string | null)[][];
  spans: ([number, number] | null)[][];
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
