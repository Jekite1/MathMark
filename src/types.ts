export interface Projection {
  definitions: { name: string; value: string }[];
  tables: TableItem[];
  plots: string[];
  diagnostics: { message: string; start: number; end: number }[];
  pills: Pill[];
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
