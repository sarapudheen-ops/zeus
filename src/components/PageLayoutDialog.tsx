import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './PageLayoutDialog.css';

interface PageLayoutDialogProps {
  sheetId: string;
  onClose: () => void;
  onWorkbookUpdate: () => void;
}

const PageLayoutDialog: React.FC<PageLayoutDialogProps> = ({ sheetId, onClose, onWorkbookUpdate }) => {
  const [orientation, setOrientation] = useState('Portrait');
  const [size, setSize] = useState('A4');

  const handleSave = async () => {
    const pageLayout = {
      orientation,
      size,
      margins: {
        top: 1.0,
        bottom: 1.0,
        left: 1.0,
        right: 1.0,
      },
    };
    await invoke('set_page_layout', { sheetId, pageLayout });
    onWorkbookUpdate();
    onClose();
  };

  return (
    <div className="page-layout-dialog-overlay">
      <div className="page-layout-dialog">
        <h2>Page Layout</h2>
        <div>
          <label>Orientation:</label>
          <select value={orientation} onChange={(e) => setOrientation(e.target.value)}>
            <option value="Portrait">Portrait</option>
            <option value="Landscape">Landscape</option>
          </select>
        </div>
        <div>
          <label>Page Size:</label>
          <select value={size} onChange={(e) => setSize(e.target.value)}>
            <option value="A4">A4</option>
            <option value="Letter">Letter</option>
          </select>
        </div>
        <button onClick={handleSave}>Save</button>
        <button onClick={onClose}>Cancel</button>
      </div>
    </div>
  );
};

export default PageLayoutDialog;
