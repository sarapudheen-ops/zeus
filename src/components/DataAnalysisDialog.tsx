import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './DataAnalysisDialog.css';

interface DataAnalysisDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const DataAnalysisDialog: React.FC<DataAnalysisDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [tool, setTool] = useState('GoalSeek');

  return (
    <div className="data-analysis-dialog-overlay">
      <div className="data-analysis-dialog">
        <h2>Data Analysis</h2>
        <div>
          <label>Tool:</label>
          <select value={tool} onChange={(e) => setTool(e.target.value)}>
            <option value="GoalSeek">Goal Seek</option>
            <option value="DataTable">Data Table</option>
          </select>
        </div>
        {tool === 'GoalSeek' && <GoalSeek sheetId={sheetId} onWorkbookUpdate={onWorkbookUpdate} />}
        {tool === 'DataTable' && <DataTable sheetId={sheetId} onWorkbookUpdate={onWorkbookUpdate} />}
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

interface GoalSeekProps {
    sheetId: string;
    onWorkbookUpdate: () => void;
}

const GoalSeek: React.FC<GoalSeekProps> = ({ sheetId, onWorkbookUpdate }) => {
    const [targetCell, setTargetCell] = useState('');
    const [targetValue, setTargetValue] = useState(0);
    const [changingCell, setChangingCell] = useState('');

    const handleGoalSeek = async () => {
        await invoke('goal_seek', { sheetId, targetCell, targetValue, changingCell });
        onWorkbookUpdate();
    };

    return (
        <div>
            <h3>Goal Seek</h3>
            <div>
                <label>Target Cell:</label>
                <input type="text" value={targetCell} onChange={(e) => setTargetCell(e.target.value)} />
            </div>
            <div>
                <label>Target Value:</label>
                <input type="number" value={targetValue} onChange={(e) => setTargetValue(parseFloat(e.target.value))} />
            </div>
            <div>
                <label>Changing Cell:</label>
                <input type="text" value={changingCell} onChange={(e) => setChangingCell(e.target.value)} />
            </div>
            <button onClick={handleGoalSeek}>Run</button>
        </div>
    );
};

interface DataTableProps {
    sheetId: string;
    onWorkbookUpdate: () => void;
}

const DataTable: React.FC<DataTableProps> = ({ sheetId, onWorkbookUpdate }) => {
    const [tableRange, setTableRange] = useState('');
    const [rowInput, setRowInput] = useState('');
    const [colInput, setColInput] = useState('');

    const handleDataTable = async () => {
        const dataTable = {
            table_range: tableRange,
            row_input: rowInput,
            col_input: colInput,
        };
        await invoke('calculate_data_table', { sheetId, dataTable });
        onWorkbookUpdate();
    };

    return (
        <div>
            <h3>Data Table</h3>
            <div>
                <label>Table Range:</label>
                <input type="text" value={tableRange} onChange={(e) => setTableRange(e.target.value)} />
            </div>
            <div>
                <label>Row Input Cell:</label>
                <input type="text" value={rowInput} onChange={(e) => setRowInput(e.target.value)} />
            </div>
            <div>
                <label>Column Input Cell:</label>
                <input type="text" value={colInput} onChange={(e) => setColInput(e.target.value)} />
            </div>
            <button onClick={handleDataTable}>Run</button>
        </div>
    );
};

export default DataAnalysisDialog;
