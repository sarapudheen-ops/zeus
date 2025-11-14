import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './SparklineDialog.css';

interface SparklineDialogProps {
  sheetId: string;
  row: number;
  col: number;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const SparklineDialog: React.FC<SparklineDialogProps> = ({ sheetId, row, col, onClose, onWorkbookUpdate }) => {
  const [dataRange, setDataRange] = useState('');
  const [sparklineType, setSparklineType] = useState('Line');

  const handleCreate = async () => {
    const sparkline = {
      data_range: dataRange,
      sparkline_type: sparklineType,
      options: {
        line_color: 'black',
        fill_color: 'lightblue',
        negative_color: 'red',
        high_point_color: 'green',
        low_point_color: 'red',
      },
    };
    await invoke('add_sparkline', { sheetId, row, col, sparkline });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="sparkline-dialog-overlay">
      <div className="sparkline-dialog">
        <h2>Create Sparkline</h2>
        <div>
          <label>Data Range:</label>
          <input type="text" value={dataRange} onChange={(e) => setDataRange(e.target.value)} />
        </div>
        <div>
          <label>Sparkline Type:</label>
          <select value={sparklineType} onChange={(e) => setSparklineType(e.target.value)}>
            <option value="Line">Line</option>
            <option value="Column">Column</option>
            <option value="WinLoss">Win/Loss</option>
          </select>
        </div>
        <button onClick={handleCreate}>Create</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default SparklineDialog;
