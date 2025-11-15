import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './ChartDialog.css';
import { Bar } from 'react-chartjs-2';

interface ChartDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const ChartDialog: React.FC<ChartDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [chartType, setChartType] = useState('Bar');
  const [dataRange, setDataRange] = useState('');

  const handleCreate = async () => {
    const chart = {
      id: '', // The backend will generate an ID
      chart_type: chartType,
      data_range: dataRange,
      options: {
        title: 'My Chart',
        x_axis_label: 'X-Axis',
        y_axis_label: 'Y-Axis',
      },
    };
    await invoke('add_chart', { sheetId, chart });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="chart-dialog-overlay">
      <div className="chart-dialog">
        <h2>Create Chart</h2>
        <div>
          <label>Chart Type:</label>
          <select value={chartType} onChange={(e) => setChartType(e.target.value)}>
            <option value="Bar">Bar</option>
            <option value="Line">Line</option>
            <option value="Pie">Pie</option>
          </select>
        </div>
        <div>
          <label>Data Range:</label>
          <input type="text" value={dataRange} onChange={(e) => setDataRange(e.target.value)} />
        </div>
        <button onClick={handleCreate}>Create</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default ChartDialog;
