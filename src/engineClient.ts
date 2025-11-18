import { SheetSnapshot, EvaluationResult } from './types';

declare global {
  interface Window {
    __TAURI__: {
      invoke: (cmd: string, args: Record<string, unknown>) => Promise<any>;
    };
  }
}

export async function evaluateSheet(sheet: SheetSnapshot): Promise<EvaluationResult> {
  return await window.__TAURI__.invoke("evaluate_sheet_cmd", { sheet });
}
