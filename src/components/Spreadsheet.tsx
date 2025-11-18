import React, { useState, useEffect } from 'react';
import { SheetSnapshot, EvaluationResult, CellData } from '../types';
import { evaluateSheet } from '../engineClient';

const Spreadsheet: React.FC = () => {
  const [cells, setCells] = useState<Record<string, CellData>>({
    'A1': { raw: '10' },
    'B1': { raw: '20' },
    'C1': { raw: '=A1+B1', formula: '=A1+B1' },
  });
  const [evaluationResult, setEvaluationResult] = useState<EvaluationResult | null>(null);

  useEffect(() => {
    const snapshot: SheetSnapshot = { cells };
    evaluateSheet(snapshot).then(setEvaluationResult);
  }, [cells]);

  const handleCellChange = (address: string, raw: string) => {
    const newCells = { ...cells };
    const newCellData: CellData = { raw };
    if (raw.startsWith('=')) {
      newCellData.formula = raw;
    }
    newCells[address] = newCellData;
    setCells(newCells);
  };

  return (
    <div>
      <h1>Minimal Spreadsheet</h1>
      <table border={1}>
        <thead>
          <tr>
            <th></th>
            <th>A</th>
            <th>B</th>
            <th>C</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <th>1</th>
            <td><input value={cells['A1']?.raw || ''} onChange={(e) => handleCellChange('A1', e.target.value)} /></td>
            <td><input value={cells['B1']?.raw || ''} onChange={(e) => handleCellChange('B1', e.target.value)} /></td>
            <td><input value={cells['C1']?.raw || ''} onChange={(e) => handleCellChange('C1', e.target.value)} /></td>
          </tr>
        </tbody>
      </table>
      <h2>Evaluation Result</h2>
      <pre>{JSON.stringify(evaluationResult, null, 2)}</pre>
    </div>
  );
};

export default Spreadsheet;
