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
  onShowDataValidationDialog: () => void;
  onShowSortDialog: () => void;
  onShowFilterDialog: () => void;
  onShowFindAndReplaceDialog: () => void;
  onShowChartDialog: () => void;
  onFreezePanes: () => void;
  onProtectSheet: () => void;
  onShowDataAnalysisDialog: () => void;
  onToggleHighContrast: () => void;
  onChangeFontSize: () => void;
  onToggleComments: () => void;
  onShowCustomFunctionDialog: () => void;
  onShowAskMyDataDialog: () => void;
}

const MenuBar: React.FC<MenuBarProps> = ({ onWorkbookUpdate, onShowPivotTableDialog, onShowSparklineDialog, onShowHyperlinkDialog, onShowPageLayoutDialog, onShowDataValidationDialog, onShowSortDialog, onShowFilterDialog, onShowFindAndReplaceDialog, onShowChartDialog, onFreezePanes, onProtectSheet, onShowDataAnalysisDialog, onToggleHighContrast, onChangeFontSize, onToggleComments, onShowCustomFunctionDialog, onShowAskMyDataDialog }) => {
  const handleUndo = async () => {
    await invoke('undo');
    onWorkbookUpdate();
  };

  const handleRedo = async () => {
    await invoke('redo');
    onWorkbookUpdate();
  };

  const handleCopy = async () => {
    await invoke('copy', { sheetId: 'sheet1', startRow: 0, startCol: 0, endRow: 0, endCol: 0 });
  };

  const handleCut = async () => {
    await invoke('cut', { sheetId: 'sheet1', startRow: 0, startCol: 0, endRow: 0, endCol: 0 });
  };

  const handlePaste = async () => {
    await invoke('paste', { sheetId: 'sheet1', row: 0, col: 0 });
    onWorkbookUpdate();
  };

  const handleSave = async () => {
    const filePath = await save();
    if (filePath) {
      await invoke('save_workbook', { filePath });
      onWorkbookUpdate();
    }
  };

  const handleImportExcel = async () => {
    const filePath = await open({
      filters: [{
        name: 'Excel',
        extensions: ['xlsx', 'xls']
      }]
    });
    if (filePath) {
      await invoke('import_excel', { filePath });
      onWorkbookUpdate();
    }
  };

  const handleExportExcel = async () => {
    const filePath = await save({
      filters: [{
        name: 'Excel',
        extensions: ['xlsx']
      }]
    });
    if (filePath) {
      await invoke('export_excel', { filePath });
    }
  };

  const handleImportCsv = async () => {
    const filePath = await open({
      filters: [{
        name: 'CSV',
        extensions: ['csv']
      }]
    });
    if (filePath) {
      await invoke('import_csv', { filePath });
      onWorkbookUpdate();
    }
  };

  const handleExportCsv = async () => {
    const filePath = await save({
      filters: [{
        name: 'CSV',
        extensions: ['csv']
      }]
    });
    if (filePath) {
      await invoke('export_csv', { filePath });
    }
  };

  const handlePrint = async () => {
    const html: string = await invoke('print_sheet', { sheetId: 'sheet1' });
    const iframe = document.createElement('iframe');
    iframe.style.display = 'none';
    document.body.appendChild(iframe);
    iframe.contentDocument?.write(html);
    iframe.contentDocument?.close();
    iframe.contentWindow?.print();
    document.body.removeChild(iframe);
  };

  const handleOpen = async () => {
    const filePath = await open();
    if (filePath) {
      await invoke('load_workbook', { filePath });
      onWorkbookUpdate();
    }
  };

  return (
    <div className="menu-bar-container" role="menubar">
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        File
        <div className="menu-dropdown" role="menu">
          <div onClick={handleSave} role="menuitem">Save</div>
          <div onClick={handleOpen} role="menuitem">Open</div>
          <div onClick={handleImportExcel} role="menuitem">Import Excel</div>
          <div onClick={handleExportExcel} role="menuitem">Export Excel</div>
          <div onClick={handleImportCsv} role="menuitem">Import CSV</div>
          <div onClick={handleExportCsv} role="menuitem">Export CSV</div>
          <div onClick={handlePrint} role="menuitem">Print</div>
        </div>
      </div>
      <div className="menu-item" role="menuitem" onClick={onShowPivotTableDialog}>
        Pivot Table
      </div>
      <div className="menu-item" role="menuitem" onClick={onShowSparklineDialog}>
        Sparkline
      </div>
      <div className="menu-item" role="menuitem" onClick={onShowHyperlinkDialog}>
        Hyperlink
      </div>
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        Format
        <div className="menu-dropdown" role="menu">
          <div onClick={onShowPageLayoutDialog} role="menuitem">Page Layout</div>
        </div>
      </div>
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        Edit
        <div className="menu-dropdown" role="menu">
          <div onClick={handleUndo} role="menuitem">Undo</div>
          <div onClick={handleRedo} role="menuitem">Redo</div>
          <div onClick={handleCopy} role="menuitem">Copy</div>
          <div onClick={handleCut} role="menuitem">Cut</div>
          <div onClick={handlePaste} role="menuitem">Paste</div>
          <div onClick={onShowFindAndReplaceDialog} role="menuitem">Find and Replace</div>
        </div>
      </div>
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        Data
        <div className="menu-dropdown" role="menu">
          <div onClick={onShowDataValidationDialog} role="menuitem">Data Validation</div>
          <div onClick={onShowSortDialog} role="menuitem">Sort</div>
          <div onClick={onShowFilterDialog} role="menuitem">Filter</div>
          <div onClick={onShowDataAnalysisDialog} role="menuitem">Data Analysis</div>
          <div onClick={onShowAskMyDataDialog} role="menuitem">Ask My Data</div>
        </div>
      </div>
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        Insert
        <div className="menu-dropdown" role="menu">
          <div onClick={onShowChartDialog} role="menuitem">Chart</div>
        </div>
      </div>
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        View
        <div className="menu-dropdown" role="menu">
          <div onClick={onFreezePanes} role="menuitem">Freeze Panes</div>
          <div onClick={onToggleHighContrast} role="menuitem">Toggle High Contrast</div>
          <div onClick={onChangeFontSize} role="menuitem">Change Font Size</div>
          <div onClick={onToggleComments} role="menuitem">Toggle Comments</div>
        </div>
      </div>
      <div className="menu-item" role="menuitem" aria-haspopup="true">
        Tools
        <div className="menu-dropdown" role="menu">
          <div onClick={onProtectSheet} role="menuitem">Protect Sheet</div>
          <div onClick={onShowCustomFunctionDialog} role="menuitem">Custom Functions</div>
        </div>
      </div>
    </div>
  );
};

export default MenuBar;
