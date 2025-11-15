import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './SortDialog.css';

interface SortDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const SortDialog: React.FC<SortDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [column, setColumn] = useState(0);
  const [direction, setDirection] = useState('Ascending');

  const handleSort = async () => {
    const sortCriteria = [{
      column,
      direction,
    }];
    await invoke('sort_range', { sheetId, startRow: 0, startCol: 0, endRow: 100, endCol: 26, sortCriteria });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="sort-dialog-overlay">
      <div className="sort-dialog">
        <h2>Sort Range</h2>
        <div>
          <label>Column:</label>
          <input type="number" value={column} onChange={(e) => setColumn(parseInt(e.target.value, 10))} />
        </div>
        <div>
          <label>Direction:</label>
          <select value={direction} onChange={(e) => setDirection(e.target.value)}>
            <option value="Ascending">Ascending</option>
            <option value="Descending">Descending</option>
          </select>
        </div>
        <button onClick={handleSort}>Sort</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default SortDialog;
