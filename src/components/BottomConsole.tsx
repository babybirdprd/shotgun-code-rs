"use client";
import React, { useRef, useEffect } from 'react';
import { LogMessage } from '@/lib/types';

interface BottomConsoleProps {
  logMessages: LogMessage[];
  height: number; // in pixels
}

const BottomConsole: React.FC<BottomConsoleProps> = ({ logMessages, height }) => {
  const consoleContentRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (consoleContentRef.current) {
      consoleContentRef.current.scrollTop = consoleContentRef.current.scrollHeight;
    }
  }, [logMessages]);

  const getLogColor = (type: LogMessage['type']): string => {
    switch (type) {
      case 'error': return 'text-red-500 dark:text-red-400';
      case 'warn': return 'text-yellow-500 dark:text-yellow-400';
      case 'success': return 'text-green-500 dark:text-green-400';
      case 'debug': return 'text-purple-500 dark:text-purple-400';
      case 'info':
      default:
        return 'text-gray-700 dark:text-gray-300';
    }
  };

  return (
    <div 
      style={{ height: `${height}px` }} 
      className="bg-gray-100 dark:bg-gray-800 p-3 text-xs overflow-y-auto border-t border-gray-300 dark:border-gray-700 select-text"
    >
      <div ref={consoleContentRef} className="flex flex-col space-y-1">
        {logMessages.map((log, index) => (
          <div key={index} className={`whitespace-pre-wrap break-words ${getLogColor(log.type)}`}>
            <span className="font-medium text-gray-500 dark:text-gray-400">[{log.timestamp}]</span> 
            {log.type !== 'info' && <span className="font-semibold"> [{log.type.toUpperCase()}] </span>}
            {log.message}
          </div>
        ))}
        {logMessages.length === 0 && (
          <div className="text-gray-500 dark:text-gray-400">Console is empty.</div>
        )}
      </div>
    </div>
  );
};

export default BottomConsole;