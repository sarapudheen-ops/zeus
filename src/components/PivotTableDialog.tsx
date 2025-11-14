import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './PivotTableDialog.css';

interface PivotTableDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const PivotTableDialog: React.FC<PivotTableDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [sourceRange, setSourceRange] = useState('');
  const [rowFields, setRowFields] = useState('');
  const [columnFields, setColumnFields] = useState('');
  const [valueFields, setValueFields] = useState('');

  const handleCreate = async () => {
    const pivotTable = {
      id: '', // The backend will generate an ID
      source_range: sourceRange,
      row_fields: rowFields.split(','),
      column_fields: columnFields.split(','),
      value_fields: [{ source_column: valueFields, aggregation: 'Sum' }],
      filter_fields: [],
    };
    await invoke('create_pivot_table', { sheetId, pivotTable });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="pivot-table-dialog-overlay">
      <div className="pivot-table-dialog">
        <h2>Create Pivot Table</h2>
        <div>
          <label>Source Range:</label>
          <input type="text" value={sourceRange} onChange={(e) => setSourceRange(e.target.value)} />
        </div>
        <div>
          <label>Row Fields:</label>
          <input type="text" value={rowFields} onChange={(e) => setRowFields(e.target.value)} />
        </div>
        <div>
          <label>Column Fields:</label>
          <input type="text" value={columnFields} onChange={(e) => setColumnFields(e.target.value)} />
        </div>
        <div>
          <label>Value Fields:</label>
          <input type="text" value={valueFields} onChange={(e) => setValueFields(e.target.value)} />
        </div>
        <button onClick={handleCreate}>Create</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default PivotTableDialog;
