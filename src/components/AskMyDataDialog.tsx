import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api';
import './AskMyDataDialog.css';

interface AskMyDataDialogProps {
  sheetId: string;
  onClose: () => void;
}

const AskMyDataDialog: React.FC<AskMyDataDialogProps> = ({ sheetId, onClose }) => {
  const [question, setQuestion] = useState('');
  const [answer, setAnswer] = useState('');

  const handleAsk = async () => {
    const result: string = await invoke('ask_my_data', { sheetId, question });
    setAnswer(result);
  };

  return (
    <div className="ask-my-data-dialog">
      <div className="dialog-content">
        <h2>Ask My Data</h2>
        <textarea
          value={question}
          onChange={(e) => setQuestion(e.target.value)}
          placeholder="Ask a question about your data..."
        />
        <button onClick={handleAsk}>Ask</button>
        {answer && <div className="answer">{answer}</div>}
        <button onClick={onClose}>Close</button>
      </div>
    </div>
  );
};

export default AskMyDataDialog;
