import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './DataValidationDialog.css';

interface DataValidationDialogProps {
  sheetId: string;
  row: number;
  col: number;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const DataValidationDialog: React.FC<DataValidationDialogProps> = ({ sheetId, row, col, onClose, onWorkbookUpdate }) => {
  const [rule, setRule] = useState('WholeNumber');

  const handleCreate = async () => {
    const dataValidation = {
      rule,
      allow_blank: true,
      show_input_message: true,
      show_error_alert: true,
      prompt_title: '',
      prompt_body: '',
      error_title: '',
      error_body: '',
    };
    await invoke('set_data_validation', { sheetId, row, col, dataValidation });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="data-validation-dialog-overlay">
      <div className="data-validation-dialog">
        <h2>Data Validation</h2>
        <div>
          <label>Rule:</label>
          <select value={rule} onChange={(e) => setRule(e.target.value)}>
            <option value="WholeNumber">Whole Number</option>
            <option value="Decimal">Decimal</option>
            <option value="List">List</option>
            <option value="Date">Date</option>
            <option value="Time">Time</option>
            <option value="TextLength">Text Length</option>
            <option value="Custom">Custom</option>
          </select>
        </div>
        <button onClick={handleCreate}>Create</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default DataValidationDialog;
