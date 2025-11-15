import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './FilterDialog.css';

interface FilterDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const FilterDialog: React.FC<FilterDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [column, setColumn] = useState(0);
  const [criteria, setCriteria] = useState('');

  const handleFilter = async () => {
    const filterCriteria = [{
      column,
      criteria,
    }];
    await invoke('filter_range', { sheetId, startRow: 0, startCol: 0, endRow: 100, endCol: 26, filterCriteria });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="filter-dialog-overlay">
      <div className="filter-dialog">
        <h2>Filter Range</h2>
        <div>
          <label>Column:</label>
          <input type="number" value={column} onChange={(e) => setColumn(parseInt(e.target.value, 10))} />
        </div>
        <div>
          <label>Criteria:</label>
          <input type="text" value={criteria} onChange={(e) => setCriteria(e.target.value)} />
        </div>
        <button onClick={handleFilter}>Filter</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default FilterDialog;
