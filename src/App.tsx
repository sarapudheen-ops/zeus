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
import FormattingToolbar from './components/FormattingToolbar';
import DataValidationDialog from './components/DataValidationDialog';
import SortDialog from './components/SortDialog';
import FilterDialog from './components/FilterDialog';
import FindAndReplaceDialog from './components/FindAndReplaceDialog';
import ChartDialog from './components/ChartDialog';
import DataAnalysisDialog from './components/DataAnalysisDialog';
import CommentSidebar from './components/CommentSidebar';
import CustomFunctionDialog from './components/CustomFunctionDialog';
import AskMyDataDialog from './components/AskMyDataDialog';
import { Workbook, Sheet, CellComment } from './types';
import './high-contrast.css';
import './font-sizes.css';

function App() {
  const [workbook, setWorkbook] = useState<Workbook | null>(null);
  const [formula, setFormula] = useState('');
  const [showPivotTableDialog, setShowPivotTableDialog] = useState(false);
  const [showSparklineDialog, setShowSparklineDialog] = useState(false);
  const [showHyperlinkDialog, setShowHyperlinkDialog] = useState(false);
  const [showPageLayoutDialog, setShowPageLayoutDialog] = useState(false);
  const [showDataValidationDialog, setShowDataValidationDialog] = useState(false);
  const [showSortDialog, setShowSortDialog] = useState(false);
  const [showFilterDialog, setShowFilterDialog] = useState(false);
  const [showFindAndReplaceDialog, setShowFindAndReplaceDialog] = useState(false);
  const [showChartDialog, setShowChartDialog] = useState(false);
  const [showDataAnalysisDialog, setShowDataAnalysisDialog] = useState(false);
  const [showCommentSidebar, setShowCommentSidebar] = useState(false);
  const [showCustomFunctionDialog, setShowCustomFunctionDialog] = useState(false);
  const [showAskMyDataDialog, setShowAskMyDataDialog] = useState(false);
  const [selectedCell, setSelectedCell] = useState<{ row: number; col: number } | null>(null);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey) {
        switch (e.key) {
          case 's':
            e.preventDefault();
            handleSave();
            break;
          case 'o':
            e.preventDefault();
            handleOpen();
            break;
          case 'z':
            e.preventDefault();
            handleUndo();
            break;
          case 'y':
            e.preventDefault();
            handleRedo();
            break;
        }
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => {
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, [workbook]);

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

  const handleShowDataValidationDialog = () => {
    if (selectedCell) {
      setShowDataValidationDialog(true);
    } else {
      alert('Please select a cell to add data validation.');
    }
  };

  const handleShowSortDialog = () => {
    setShowSortDialog(true);
  };

  const handleShowFilterDialog = () => {
    setShowFilterDialog(true);
  };

  const handleShowFindAndReplaceDialog = () => {
    setShowFindAndReplaceDialog(true);
  };

  const handleShowChartDialog = () => {
    setShowChartDialog(true);
  };

  const handleFreezePanes = () => {
    if (selectedCell) {
      invoke('set_freeze_panes', { sheetId: workbook?.active_sheet_id, freezePanes: { row: selectedCell.row, column: selectedCell.col } });
    }
  };

  const handleProtectSheet = () => {
    const password = prompt('Enter password to protect sheet');
    invoke('protect_sheet', { sheetId: workbook?.active_sheet_id, password });
  };

  const handleShowDataAnalysisDialog = () => {
    setShowDataAnalysisDialog(true);
  };

  const handleSave = async () => {
    const filePath = await invoke('save_workbook', { filePath: workbook?.current_file_path });
    onWorkbookUpdate();
  };

  const handleOpen = async () => {
    const filePath = await invoke('load_workbook', { filePath: '' });
    onWorkbookUpdate();
  };

  const handleUndo = async () => {
    await invoke('undo');
    onWorkbookUpdate();
  };

  const handleRedo = async () => {
    await invoke('redo');
    onWorkbookUpdate();
  };

  const handleToggleHighContrast = () => {
    document.body.classList.toggle('high-contrast');
  };

  const handleChangeFontSize = () => {
    const fontSizes = ['font-size-small', 'font-size-medium', 'font-size-large'];
    const currentFontSize = Array.from(document.body.classList).find((c) => c.startsWith('font-size-'));
    if (currentFontSize) {
      const currentIndex = fontSizes.indexOf(currentFontSize);
      const nextIndex = (currentIndex + 1) % fontSizes.length;
      document.body.classList.remove(currentFontSize);
      document.body.classList.add(fontSizes[nextIndex]);
    } else {
      document.body.classList.add('font-size-medium');
    }
  };

  const handleToggleComments = () => {
    setShowCommentSidebar(!showCommentSidebar);
  };

  const handleShowCustomFunctionDialog = () => {
    setShowCustomFunctionDialog(true);
  };

  const handleShowAskMyDataDialog = () => {
    setShowAskMyDataDialog(true);
  };

  const handleSelectCell = (row: number, col: number) => {
    setSelectedCell({ row, col });
  };

  return (
    <div className="App">
      <MenuBar onWorkbookUpdate={handleWorkbookUpdate} onShowPivotTableDialog={handleShowPivotTableDialog} onShowSparklineDialog={handleShowSparklineDialog} onShowHyperlinkDialog={handleShowHyperlinkDialog} onShowPageLayoutDialog={handleShowPageLayoutDialog} onShowDataValidationDialog={handleShowDataValidationDialog} onShowSortDialog={handleShowSortDialog} onShowFilterDialog={handleShowFilterDialog} onShowFindAndReplaceDialog={handleShowFindAndReplaceDialog} onShowChartDialog={handleShowChartDialog} onFreezePanes={handleFreezePanes} onProtectSheet={handleProtectSheet} onShowDataAnalysisDialog={handleShowDataAnalysisDialog} onToggleHighContrast={handleToggleHighContrast} onChangeFontSize={handleChangeFontSize} onToggleComments={handleToggleComments} onShowCustomFunctionDialog={handleShowCustomFunctionDialog} onShowAskMyDataDialog={handleShowAskMyDataDialog} />
      <FormattingToolbar />
      <FormulaBar formula={formula} onFormulaChange={handleFormulaChange} />
      <Tabs
        sheets={workbook.sheets}
        activeSheetId={workbook.active_sheet_id}
        onSelectSheet={handleSelectSheet}
        onWorkbookUpdate={handleWorkbookUpdate}
      />
      <Grid sheetId={workbook.active_sheet_id} onSelectCell={handleSelectCell} />
      <StatusBar />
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
      {showDataValidationDialog && selectedCell && (
        <DataValidationDialog
          sheetId={workbook.active_sheet_id}
          row={selectedCell.row}
          col={selectedCell.col}
          onClose={() => setShowDataValidationDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showSortDialog && (
        <SortDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowSortDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showFilterDialog && (
        <FilterDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowFilterDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showFindAndReplaceDialog && (
        <FindAndReplaceDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowFindAndReplaceDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showChartDialog && (
        <ChartDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowChartDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showDataAnalysisDialog && (
        <DataAnalysisDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowDataAnalysisDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showCommentSidebar && (
        <CommentSidebar
          comments={[]}
          onReply={(commentId, reply) => {
            invoke('reply_to_comment', { sheetId: workbook?.active_sheet_id, row: selectedCell?.row, col: selectedCell?.col, commentId, reply });
            onWorkbookUpdate();
          }}
        />
      )}
      {showCustomFunctionDialog && (
        <CustomFunctionDialog
          onClose={() => setShowCustomFunctionDialog(false)}
          onWorkbookUpdate={handleWorkbookUpdate}
        />
      )}
      {showAskMyDataDialog && (
        <AskMyDataDialog
          sheetId={workbook.active_sheet_id}
          onClose={() => setShowAskMyDataDialog(false)}
        />
      )}
    </div>
  );
}

export default App;
