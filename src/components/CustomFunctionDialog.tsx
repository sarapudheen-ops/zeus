import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './CustomFunctionDialog.css';

interface CustomFunctionDialogProps {
  onClose: () => void;
}

const CustomFunctionDialog: React.FC<CustomFunctionDialogProps> = ({ onClose }) => {
  const [name, setName] = useState('');
  const [code, setCode] = useState('');

  const handleSave = async () => {
    await invoke('add_custom_function', { name, code });
    onClose();
  };

  return (
    <div className="custom-function-dialog-overlay">
      <div className="custom-function-dialog">
        <h2>Custom Functions</h2>
        <div>
          <label>Name:</label>
          <input type="text" value={name} onChange={(e) => setName(e.target.value)} />
        </div>
        <div>
          <label>Code:</label>
          <textarea value={code} onChange={(e) => setCode(e.target.value)} />
        </div>
        <button onClick={handleSave}>Save</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default CustomFunctionDialog;
