import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './FindAndReplaceDialog.css';

interface FindAndReplaceDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const FindAndReplaceDialog: React.FC<FindAndReplaceDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [find, setFind] = useState('');
  const [replace, setReplace] = useState('');

  const handleFind = async () => {
    await invoke('find', { sheetId, text: find });
  };

  const handleReplace = async () => {
    await invoke('replace', { sheetId, find, replace });
    onWorkbookUpdate();
  };

  return (
    <div className="find-and-replace-dialog-overlay">
      <div className="find-and-replace-dialog">
        <h2>Find and Replace</h2>
        <div>
          <label>Find:</label>
          <input type="text" value={find} onChange={(e) => setFind(e.target.value)} />
        </div>
        <div>
          <label>Replace:</label>
          <input type="text" value={replace} onChange={(e) => setReplace(e.target.value)} />
        </div>
        <button onClick={handleFind}>Find</button>
        <button onClick={handleReplace}>Replace</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default FindAndReplaceDialog;
