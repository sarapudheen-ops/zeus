import React, { useState, useRef, useEffect } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { invoke } from '@tauri-apps/api';
import './Grid.css';
import { SpillRange, Sheet, Cell, Sparkline as SparklineType } from '../types';
import Sparkline from './Sparkline';

const ROWS = 10000;
const COLS = 100;

interface GridProps {
  sheetId: string;
  onSelectCell: (row: number, col: number) => void;
}

const Grid: React.FC<GridProps> = ({ sheetId, onSelectCell }) => {
  const parentRef = useRef<HTMLDivElement>(null);
  const [sheetData, setSheetData] = useState<Sheet | null>(null);
  const [rowHeaderContextMenu, setRowHeaderContextMenu] = useState<{ x: number; y: number; row: number } | null>(null);
  const [colHeaderContextMenu, setColHeaderContextMenu] = useState<{ x: number; y: number; col: number } | null>(null);
  const [selection, setSelection] = useState<{ startRow: number; startCol: number; endRow: number; endCol: number } | null>(null);

  useEffect(() => {
    const fetchSheetData = async () => {
      const data: Sheet = await invoke('get_sheet_data', { sheetId });
      setSheetData(data);
    };
    fetchSheetData();
  }, [sheetId]);

  const rowVirtualizer = useVirtualizer({
    count: ROWS,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 35,
    overscan: 5,
  });

  const columnVirtualizer = useVirtualizer({
    horizontal: true,
    count: COLS,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 100,
    overscan: 5,
  });

  const getCell = (row: number, col: number): Cell | null => {
    if (!sheetData) return null;
    const spillRange = sheetData.spill_ranges?.find(
      (range) =>
        row >= range.start_row &&
        row <= range.end_row &&
        col >= range.start_col &&
        col <= range.end_col
    );
    if (spillRange) {
      const sourceCell = sheetData.cells[`${spillRange.start_row}:${spillRange.start_col}`];
      if (sourceCell && sourceCell.value.Array) {
        return {
          ...sourceCell,
          value: sourceCell.value.Array[row - spillRange.start_row][col - spillRange.start_col],
        };
      }
    }
    return sheetData.cells[`${row}:${col}`] || null;
  };

  const handleRowHeaderContextMenu = (e: React.MouseEvent, row: number) => {
    e.preventDefault();
    setRowHeaderContextMenu({ x: e.clientX, y: e.clientY, row });
  };

  const handleColHeaderContextMenu = (e: React.MouseEvent, col: number) => {
    e.preventDefault();
    setColHeaderContextMenu({ x: e.clientX, y: e.clientY, col });
  };

  const handleMouseDown = (row: number, col: number) => {
    setSelection({ startRow: row, startCol: col, endRow: row, endCol: col });
  };

  const handleMouseOver = (row: number, col: number) => {
    if (selection) {
      setSelection({ ...selection, endRow: row, endCol: col });
    }
  };

  const isSelected = (row: number, col: number) => {
    if (!selection) return false;
    const { startRow, startCol, endRow, endCol } = selection;
    const minRow = Math.min(startRow, endRow);
    const maxRow = Math.max(startRow, endRow);
    const minCol = Math.min(startCol, endCol);
    const maxCol = Math.max(startCol, endCol);
    return row >= minRow && row <= maxRow && col >= minCol && col <= maxCol;
  };

  const SparklineCell: React.FC<{ sparkline: SparklineType }> = ({ sparkline }) => {
    const [data, setData] = useState<number[]>([]);

    useEffect(() => {
      const fetchData = async () => {
        const range = sparkline.data_range.split(':');
        const start = range[0].match(/([A-Z]+)(\d+)/);
        const end = range[1].match(/([A-Z]+)(\d+)/);
        if (start && end) {
          const startCol = start[1].charCodeAt(0) - 65;
          const startRow = parseInt(start[2], 10) - 1;
          const endCol = end[1].charCodeAt(0) - 65;
          const endRow = parseInt(end[2], 10) - 1;
          const result: number[][] = await invoke('get_range', { sheetId, startRow, startCol, endRow, endCol });
          setData(result.flat());
        }
      };
      fetchData();
    }, [sparkline]);

    return <Sparkline data={data} />;
  };

  return (
    <div ref={parentRef} className="grid-container" role="grid" aria-colcount={COLS} aria-rowcount={ROWS} onClick={() => { setRowHeaderContextMenu(null); setColHeaderContextMenu(null); }}>
      <div
        style={{
          height: `${rowVirtualizer.getTotalSize()}px`,
          width: `${columnVirtualizer.getTotalSize()}px`,
          position: 'relative',
        }}
      >
        {rowVirtualizer.getVirtualItems().map((virtualRow) => (
          <React.Fragment key={virtualRow.index}>
            <div
              className="row-header"
              role="rowheader"
              aria-rowindex={virtualRow.index + 1}
              style={{
                position: 'absolute',
                top: `${virtualRow.start}px`,
                left: 0,
                width: '50px',
                height: `${virtualRow.size}px`,
              }}
              onContextMenu={(e) => handleRowHeaderContextMenu(e, virtualRow.index)}
            >
              {virtualRow.index + 1}
            </div>
            {columnVirtualizer.getVirtualItems().map((virtualColumn) => {
              const cell = getCell(virtualRow.index, virtualColumn.index);
              return (
                <div
                  key={virtualColumn.index}
                  role="gridcell"
                  aria-colindex={virtualColumn.index + 1}
                  aria-rowindex={virtualRow.index + 1}
                  aria-selected={isSelected(virtualRow.index, virtualColumn.index)}
                  className={isSelected(virtualRow.index, virtualColumn.index) ? 'selected' : ''}
                  onMouseDown={() => handleMouseDown(virtualRow.index, virtualColumn.index)}
                  onMouseOver={() => handleMouseOver(virtualRow.index, virtualColumn.index)}
                  onClick={() => onSelectCell(virtualRow.index, virtualColumn.index)}
                  style={{
                    position: 'absolute',
                    top: 0,
                    left: 0,
                    width: `${virtualColumn.size}px`,
                    height: `${virtualRow.size}px`,
                    transform: `translateX(${virtualColumn.start}px) translateY(${virtualRow.start}px)`,
                    borderBottom: '1px solid #ccc',
                    borderRight: '1px solid #ccc',
                    padding: '5px',
                  }}
                >
                  {cell?.hyperlink ? (
                    <a href={cell.hyperlink.url} target="_blank" rel="noopener noreferrer">
                      {cell.hyperlink.display}
                    </a>
                  ) : cell?.sparkline ? (
                    <SparklineCell sparkline={cell.sparkline} />
                  ) : (
                    cell?.value
                  )}
                </div>
              );
            })}
          </React.Fragment>
        ))}
        {columnVirtualizer.getVirtualItems().map((virtualColumn) => (
          <div
            key={virtualColumn.index}
            role="columnheader"
            aria-colindex={virtualColumn.index + 1}
            className="col-header"
            style={{
              position: 'absolute',
              top: 0,
              left: `${virtualColumn.start}px`,
              width: `${virtualColumn.size}px`,
              height: '35px',
            }}
            onContextMenu={(e) => handleColHeaderContextMenu(e, virtualColumn.index)}
          >
            {String.fromCharCode(65 + virtualColumn.index)}
          </div>
        ))}
      </div>
      {rowHeaderContextMenu && (
        <div className="context-menu" style={{ top: rowHeaderContextMenu.y, left: rowHeaderContextMenu.x }} role="menu">
          <div role="menuitem">Insert Row</div>
          <div role="menuitem">Delete Row</div>
        </div>
      )}
      {colHeaderContextMenu && (
        <div className="context-menu" style={{ top: colHeaderContextMenu.y, left: colHeaderContextMenu.x }} role="menu">
          <div role="menuitem">Insert Column</div>
          <div role="menuitem">Delete Column</div>
        </div>
      )}
    </div>
  );
};

export default Grid;
