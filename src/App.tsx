import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api';
import './App.css';
import Grid from './components/Grid';
import Tabs from './components/Tabs';
import FormulaBar from './components/FormulaBar';
import StatusBar from './components/StatusBar';
import MenuBar from './components/MenuBar';
import PivotTableDialog from './components/PivotTableDialog';
import SparklineDialog from './components/SparklineDialog';
import HyperlinkDialog from './components/HyperlinkDialog';
import PageLayoutDialog from './components/PageLayoutDialog';
import Spreadsheet from './components/Spreadsheet';
import { Workbook, Sheet } from './types';

function App() {
  const [workbook, setWorkbook] = useState<Workbook | null>(null);
  const [formula, setFormula] = useState('');
  const [showPivotTableDialog, setShowPivotTableDialog] = useState(false);
  const [showSparklineDialog, setShowSparklineDialog] = useState(false);
  const [showHyperlinkDialog, setShowHyperlinkDialog] = useState(false);
  const [showPageLayoutDialog, setShowPageLayoutDialog] = useState(false);
  const [selectedCell, setSelectedCell] = useState<{ row: number; col: number } | null>(null);

  useEffect(() => {
    const loadWorkbook = async () => {
      const wb: Workbook = await invoke('get_workbook');
      setWorkbook(wb);
    };
    loadWorkbook();
  }, []);

  const handleSelectSheet = (sheetId: string) => {
    setWorkbook((prev) => (prev ? { ...prev, active_sheet_id: sheetId } : null));
  };

  const handleWorkbookUpdate = async () => {
    const wb: Workbook = await invoke('get_workbook');
    setWorkbook(wb);
  };

  const handleFormulaChange = (newFormula: string) => {
    setFormula(newFormula);
  };

  if (!workbook) {
    return <div>Loading...</div>;
  }

  const handleShowPivotTableDialog = () => {
    setShowPivotTableDialog(true);
  };

  const handleShowSparklineDialog = () => {
    if (selectedCell) {
      setShowSparklineDialog(true);
    } else {
      alert('Please select a cell to add a sparkline.');
    }
  };

  const handleShowHyperlinkDialog = () => {
    if (selectedCell) {
      setShowHyperlinkDialog(true);
    } else {
      alert('Please select a cell to add a hyperlink.');
    }
  };

  const handleShowPageLayoutDialog = () => {
    setShowPageLayoutDialog(true);
  };

  const handleSelectCell = (row: number, col: number) => {
    setSelectedCell({ row, col });
  };

  return (
    <div className="App">
      <MenuBar onWorkbookUpdate={handleWorkbookUpdate} onShowPivotTableDialog={handleShowPivotTableDialog} onShowSparklineDialog={handleShowSparklineDialog} onShowHyperlinkDialog={handleShowHyperlinkDialog} onShowPageLayoutDialog={handleShowPageLayoutDialog} />
      <FormulaBar formula={formula} onFormulaChange={handleFormulaChange} />
      <Tabs
        sheets={workbook.sheets}
        activeSheetId={workbook.active_sheet_id}
        onSelectSheet={handleSelectSheet}
        onWorkbookUpdate={handleWorkbookUpdate}
      />
      <Grid onSelectCell={handleSelectCell} />
      <StatusBar />
      <Spreadsheet />
      {showPivotTableDialog && (
        <PivotTableDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowPivotTableDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showSparklineDialog && selectedCell && (
        <SparklineDialog
          sheetId={workbook.active_sheet_id}
          row={selectedCell.row}
          col={selectedCell.col}
          onClose={() => setShowSparklineDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showHyperlinkDialog && selectedCell && (
        <HyperlinkDialog
          sheetId={workbook.active_sheet_id}
          row={selectedCell.row}
          col={selectedCell.col}
          onClose={() => setShowHyperlinkDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showPageLayoutDialog && (
        <PageLayoutDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowPageLayoutDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
    </div>
  );
}

export default App;
