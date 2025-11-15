import React from 'react';
import { invoke } from '@tauri-apps/api';
import './FormulaBar.css';

interface FormulaBarProps {
  formula: string;
  onFormulaChange: (formula: string) => void;
}

const FormulaBar: React.FC<FormulaBarProps> = ({ formula, onFormulaChange }) => {
  const handleSuggestFormula = async () => {
    const query = prompt('Enter your formula query');
    if (query) {
      const suggestedFormula: string = await invoke('suggest_formula', { query });
      onFormulaChange(suggestedFormula);
    }
  };

  return (
    <div className="formula-bar-container">
      <div className="fx-label">fx</div>
      <input
        type="text"
        className="formula-input"
        value={formula}
        onChange={(e) => onFormulaChange(e.target.value)}
      />
      <button onClick={handleSuggestFormula}>Suggest</button>
    </div>
  );
};

export default FormulaBar;
