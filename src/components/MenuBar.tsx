import React from 'react';
import { invoke } from '@tauri-apps/api';
import { open, save } from '@tauri-apps/api/dialog';
import './MenuBar.css';

interface MenuBarProps {
  onWorkbookUpdate: () => void;
  onShowPivotTableDialog: () => void;
  onShowSparklineDialog: () => void;
  onShowHyperlinkDialog: () => void;
  onShowPageLayoutDialog: () => void;
}

const MenuBar: React.FC<MenuBarProps> = ({ onWorkbookUpdate, onShowPivotTableDialog, onShowSparklineDialog, onShowHyperlinkDialog, onShowPageLayoutDialog }) => {
  const handleSave = async () => {
    const filePath = await save();
    if (filePath) {
      await invoke('save_workbook', { filePath });
      onWorkbookUpdate();
    }
  };

  const handleOpen = async () => {
    const filePath = await open();
    if (filePath) {
      await invoke('load_workbook', { filePath });
      onWorkbookUpdate();
    }
  };

  return (
    <div className="menu-bar-container">
      <div className="menu-item">
        File
        <div className="menu-dropdown">
          <div onClick={handleSave}>Save</div>
          <div onClick={handleOpen}>Open</div>
        </div>
      </div>
      <div className="menu-item" onClick={onShowPivotTableDialog}>
        Pivot Table
      </div>
      <div className="menu-item" onClick={onShowSparklineDialog}>
        Sparkline
      </div>
      <div className="menu-item" onClick={onShowHyperlinkDialog}>
        Hyperlink
      </div>
      <div className="menu-item">
        Format
        <div className="menu-dropdown">
          <div onClick={onShowPageLayoutDialog}>Page Layout</div>
        </div>
      </div>
    </div>
  );
};

export default MenuBar;
