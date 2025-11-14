import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './HyperlinkDialog.css';

interface HyperlinkDialogProps {
  sheetId: string;
  row: number;
  col: number;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const HyperlinkDialog: React.FC<HyperlinkDialogProps> = ({ sheetId, row, col, onClose, onWorkbookUpdate }) => {
  const [display, setDisplay] = useState('');
  const [url, setUrl] = useState('');

  const handleCreate = async () => {
    const hyperlink = {
      display,
      url,
    };
    await invoke('add_hyperlink', { sheetId, row, col, hyperlink });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="hyperlink-dialog-overlay">
      <div className="hyperlink-dialog">
        <h2>Create Hyperlink</h2>
        <div>
          <label>Display Text:</label>
          <input type="text" value={display} onChange={(e) => setDisplay(e.target.value)} />
        </div>
        <div>
          <label>URL:</label>
          <input type="text" value={url} onChange={(e) => setUrl(e.target.value)} />
        </div>
        <button onClick={handleCreate}>Create</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default HyperlinkDialog;
