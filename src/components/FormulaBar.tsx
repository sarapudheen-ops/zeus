import React from 'react';
import './FormulaBar.css';

interface FormulaBarProps {
  formula: string;
  onFormulaChange: (formula: string) => void;
}

const FormulaBar: React.FC<FormulaBarProps> = ({ formula, onFormulaChange }) => {
  return (
    <div className="formula-bar-container">
      <div className="fx-label">fx</div>
      <input
        type="text"
        className="formula-input"
        value={formula}
        onChange={(e) => onFormulaChange(e.target.value)}
      />
    </div>
  );
};

export default FormulaBar;
