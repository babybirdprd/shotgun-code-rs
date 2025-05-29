"use client";
import React, { useState } from 'react';
import { GenerationProgressPayload } from '@/lib/types';

interface Step1Props {
  generatedContext: string;
  isLoadingContext: boolean;
  projectRoot: string;
  generationProgress: GenerationProgressPayload;
  onAction: (actionName: string, payload?: any) => void; // Kept for consistency, though button removed
}

const Step1PrepareContext: React.FC<Step1Props> = ({
  generatedContext, isLoadingContext, projectRoot, generationProgress, onAction
}) => {
  const [copyButtonText, setCopyButtonText] = useState('Copy All');

  const progressBarWidth = React.useMemo(() => {
    if (generationProgress && generationProgress.total > 0) {
      const percentage = (generationProgress.current / generationProgress.total) * 100;
      return `${Math.min(100, Math.max(0, percentage))}%`;
    }
    return isLoadingContext ? '10%' : '0%'; // Small width if loading but total unknown
  }, [generationProgress, isLoadingContext]);

  const copyGeneratedContextToClipboard = async () => {
    if (!generatedContext || generatedContext.startsWith('Error:')) return;
    try {
      await navigator.clipboard.writeText(generatedContext);
      setCopyButtonText('Copied! ✅');
      setTimeout(() => setCopyButtonText('Copy All'), 2000);
    } catch (err) {
      console.error('Failed to copy context: ', err);
      setCopyButtonText('Failed!');
      setTimeout(() => setCopyButtonText('Copy All'), 2000);
    }
  };

  return (
    <div className="p-4 h-full flex flex-col">
      {isLoadingContext && (
        <div className="flex-grow flex justify-center items-center">
          <div className="text-center w-full max-w-md">
            <p className="text-gray-600 dark:text-gray-300 mb-1 text-sm">Generating project context...</p>
            <div className="w-full bg-gray-200 dark:bg-gray-700 rounded-full h-2.5">
              <div className="bg-blue-600 h-2.5 rounded-full transition-all duration-300 ease-linear" style={{ width: progressBarWidth }}></div>
            </div>
            <p className="text-gray-500 dark:text-gray-400 mt-1 text-xs">
              {generationProgress.current} / {generationProgress.total > 0 ? generationProgress.total : 'calculating...'} items
            </p>
          </div>
        </div>
      )}

      {!isLoadingContext && projectRoot && (
        <div className="mt-0 flex-grow flex flex-col">
          {generatedContext && !generatedContext.startsWith('Error:') ? (
            <div className="flex-grow flex flex-col">
              <h3 className="text-md font-medium text-gray-700 dark:text-gray-200 mb-2">Generated Project Context:</h3>
              <textarea
                value={generatedContext}
                rows={10}
                readOnly
                className="w-full p-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm bg-gray-50 dark:bg-gray-700 dark:text-gray-200 font-mono text-xs flex-grow"
                placeholder="Context will appear here."
                style={{ minHeight: '150px' }}
              />
              <button
                onClick={copyGeneratedContextToClipboard}
                className="mt-2 px-4 py-1 bg-gray-200 dark:bg-gray-600 text-gray-700 dark:text-gray-200 font-semibold rounded-md hover:bg-gray-300 dark:hover:bg-gray-500 focus:outline-none focus:ring-2 focus:ring-gray-400 self-start"
              >
                {copyButtonText}
              </button>
            </div>
          ) : generatedContext && generatedContext.startsWith('Error:') ? (
            <div className="text-red-500 p-3 border border-red-300 rounded bg-red-50 dark:bg-red-900 dark:text-red-200 dark:border-red-700 flex-grow flex flex-col justify-center items-center">
              <h4 className="font-semibold mb-1">Error Generating Context:</h4>
              <pre className="text-xs whitespace-pre-wrap text-left w-full bg-white dark:bg-gray-800 p-2 border border-red-200 dark:border-red-600 rounded max-h-60 overflow-auto">
                {generatedContext.substring(6).trim()}
              </pre>
            </div>
          ) : (
            <p className="text-xs text-gray-500 dark:text-gray-400 mt-2 flex-grow flex justify-center items-center">
              Project context will be generated automatically. If empty, check selections and logs.
            </p>
          )}
        </div>
      )}

      {!isLoadingContext && !projectRoot && (
        <p className="text-xs text-gray-500 dark:text-gray-400 mt-2 flex-grow flex justify-center items-center">
          Select a project folder from the left sidebar to begin.
        </p>
      )}
    </div>
  );
};

export default Step1PrepareContext;