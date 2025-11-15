import React from 'react';
import './StatusBar.css';

const StatusBar: React.FC = () => {
  return (
    <div className="status-bar-container">
      <div>Ready</div>
      <div>SUM: 0</div>
      <div>COUNT: 0</div>
    </div>
  );
};

export default StatusBar;
