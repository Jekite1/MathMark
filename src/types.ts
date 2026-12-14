export interface Projection {
  definitions: { name: string; value: string }[];
  tables: TableItem[];
  plots: string[];
  diagnostics: Diagnostic[];
  pills: Pill[];
}

export interface Diagnostic {
  message: string;
  start: number;
  end: number;
}

export interface TableItem {
  columns: { name: string; unit: string | null }[];
  header_levels: HeaderGroup[][];
  rows: (string | null)[][];
}

export interface HeaderGroup {
  label: string;
  start: number;
  end: number;
}

export interface Pill {
  kind: string;
  start: number;
  end: number;
}
