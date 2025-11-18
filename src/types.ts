export interface Sheet {
  id: string;
  name: string;
  hidden: boolean;
  tab_color: string | null;
  cells: { [key: string]: any };
}

export interface Workbook {
  sheets: Sheet[];
  active_sheet_id: string;
}

export interface SpillRange {
  start_row: number;
  start_col: number;
  end_row: number;
  end_col: number;
}

export interface Sparkline {
  data_range: string;
  sparkline_type: 'Line' | 'Column' | 'WinLoss';
  options: {
    line_color: string;
    fill_color: string;
    negative_color: string;
    high_point_color: string;
    low_point_color: string;
  };
}

export interface Hyperlink {
  display: string;
  url: string;
}

export interface PageLayout {
  orientation: 'Portrait' | 'Landscape';
  size: 'A4' | 'Letter';
  margins: {
    top: number;
    bottom: number;
    left: number;
    right: number;
  };
}

export interface CellAddress {
  row: number;
  col: number;
}

export interface CellData {
  raw: string;
  formula?: string;
}

export interface SheetSnapshot {
  cells: Record<string, CellData>;
}

export type Value = number | string | boolean | null;

export interface EvaluationResult {
  values: Record<string, Value>;
  errors: Record<string, string>;
}
