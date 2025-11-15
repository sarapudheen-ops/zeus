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

export interface DataValidation {
  rule: 'WholeNumber' | 'Decimal' | 'List' | 'Date' | 'Time' | 'TextLength' | 'Custom';
  allow_blank: boolean;
  show_input_message: boolean;
  show_error_alert: boolean;
  prompt_title: string;
  prompt_body: string;
  error_title: string;
  error_body: string;
}

export interface SortCriteria {
  column: number;
  direction: 'Ascending' | 'Descending';
}

export interface FilterCriteria {
  column: number;
  criteria: string;
}

export interface Chart {
  id: string;
  chart_type: 'Bar' | 'Line' | 'Pie';
  data_range: string;
  options: ChartOptions;
}

export interface ChartOptions {
  title: string;
  x_axis_label: string;
  y_axis_label: string;
}

export interface GoalSeekResult {
  success: boolean;
  result: number;
}

export interface DataTable {
  table_range: string;
  row_input: string;
  col_input: string;
}

export interface Cell {
  value: any;
  formula: string | null;
  hyperlink: Hyperlink | null;
  comment: CellComment | null;
}

export interface CellComment {
  id: string;
  author: string;
  text: string;
  replies: CellComment[];
}
