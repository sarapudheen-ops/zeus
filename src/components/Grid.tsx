import React, { useState, useRef, useEffect } from 'react';
import { useVirtualizer } from '@tanstack/react-virtual';
import { invoke } from '@tauri-apps/api';
import './Grid.css';
import { SpillRange } from '../types';

const ROWS = 10000;
const COLS = 100;

interface GridProps {
  onSelectCell: (row: number, col: number) => void;
}

const Grid: React.FC<GridProps> = ({ onSelectCell }) => {
  const parentRef = useRef<HTMLDivElement>(null);
  const [spillRanges, setSpillRanges] = useState<SpillRange[]>([]);

  useEffect(() => {
    const fetchSpillRanges = async () => {
      const ranges: SpillRange[] = await invoke('get_spill_ranges', { sheetId: 'sheet1' });
      setSpillRanges(ranges);
    };
    fetchSpillRanges();
  }, []);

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

  const isInSpillRange = (row: number, col: number) => {
    return spillRanges.some(
      (range) =>
        row >= range.start_row &&
        row <= range.end_row &&
        col >= range.start_col &&
        col <= range.end_col
    );
  };

  return (
    <div ref={parentRef} className="grid-container">
      <div
        style={{
          height: `${rowVirtualizer.getTotalSize()}px`,
          width: `${columnVirtualizer.getTotalSize()}px`,
          position: 'relative',
        }}
      >
        {rowVirtualizer.getVirtualItems().map((virtualRow) => (
          <React.Fragment key={virtualRow.index}>
            {columnVirtualizer.getVirtualItems().map((virtualColumn) => (
              <div
                key={virtualColumn.index}
                className={isInSpillRange(virtualRow.index, virtualColumn.index) ? 'in-spill-range' : ''}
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
                Row {virtualRow.index}, Col {virtualColumn.index}
              </div>
            ))}
          </React.Fragment>
        ))}
      </div>
    </div>
  );
};

export default Grid;
