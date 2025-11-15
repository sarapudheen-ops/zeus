import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './Tabs.css';
import { Sheet } from '../types';

interface TabsProps {
  sheets: Sheet[];
  activeSheetId: string;
  onSelectSheet: (sheetId: string) => void;
  onWorkbookUpdate: () => void;
}

const Tabs: React.FC<TabsProps> = ({ sheets, activeSheetId, onSelectSheet, onWorkbookUpdate }) => {
  const [contextMenu, setContextMenu] = useState<{ x: number; y: number; sheetId: string } | null>(null);
  const [showHiddenSheets, setShowHiddenSheets] = useState(false);

  const handleContextMenu = (e: React.MouseEvent, sheetId: string) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY, sheetId });
  };

  const handleRename = async () => {
    if (contextMenu) {
      const newName = prompt('Enter new sheet name');
      if (newName) {
        await invoke('rename_sheet', { sheetId: contextMenu.sheetId, newName });
        onWorkbookUpdate();
      }
      setContextMenu(null);
    }
  };

  const handleDuplicate = async () => {
    if (contextMenu) {
      await invoke('duplicate_sheet', { sheetId: contextMenu.sheetId });
      onWorkbookUpdate();
      setContextMenu(null);
    }
  };

  const handleHide = async () => {
    if (contextMenu) {
      await invoke('hide_sheet', { sheetId: contextMenu.sheetId });
      onWorkbookUpdate();
      setContextMenu(null);
    }
  };

  const handleUnhide = async (sheetId: string) => {
    await invoke('unhide_sheet', { sheetId });
    onWorkbookUpdate();
    setShowHiddenSheets(false);
  };

  const handleSetTabColor = async (color: string | null) => {
    if (contextMenu) {
      await invoke('set_sheet_tab_color', { sheetId: contextMenu.sheetId, color });
      onWorkbookUpdate();
      setContextMenu(null);
    }
  };

  const hiddenSheets = sheets.filter((sheet) => sheet.hidden);

  return (
    <div className="tabs-container" onClick={() => setContextMenu(null)} role="tablist">
      {sheets.filter(s => !s.hidden).map((sheet) => (
        <div
          key={sheet.id}
          className={`tab ${sheet.id === activeSheetId ? 'active' : ''}`}
          style={{ borderBottomColor: sheet.tab_color || 'transparent' }}
          onClick={() => onSelectSheet(sheet.id)}
          onContextMenu={(e) => handleContextMenu(e, sheet.id)}
          role="tab"
          aria-selected={sheet.id === activeSheetId}
          aria-controls={`sheet-panel-${sheet.id}`}
        >
          {sheet.name}
        </div>
      ))}
      {hiddenSheets.length > 0 && (
        <div className="tab" onClick={() => setShowHiddenSheets(!showHiddenSheets)} role="button" aria-haspopup="true">
          ...
        </div>
      )}
      {showHiddenSheets && (
        <div className="context-menu" style={{ top: '40px', left: '0' }} role="menu">
          {hiddenSheets.map((sheet) => (
            <div key={sheet.id} onClick={() => handleUnhide(sheet.id)} role="menuitem">
              {sheet.name}
            </div>
          ))}
        </div>
      )}
      {contextMenu && (
        <div className="context-menu" style={{ top: contextMenu.y, left: contextMenu.x }} role="menu">
          <div onClick={handleRename} role="menuitem">Rename</div>
          <div onClick={handleDuplicate} role="menuitem">Duplicate</div>
          <div onClick={handleHide} role="menuitem">Hide</div>
          <div onClick={() => handleSetTabColor('#ff0000')} role="menuitem">Set Red Tab Color</div>
          <div onClick={() => handleSetTabColor(null)} role="menuitem">Clear Tab Color</div>
        </div>
      )}
    </div>
  );
};

export default Tabs;
