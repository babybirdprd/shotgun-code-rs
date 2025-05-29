"use client";
import React, { useState, useEffect, useMemo } from 'react';
import { LogMessage } from '@/lib/types';

interface Step4ApplyPatchProps {
  splitDiffs: string[];
  isLoading: boolean;
  projectRoot: string;
  initialSplitLineLimit: number;
  onAction: (actionName: string, payload?: any) => void;
  onAddLog: (message: string, type?: LogMessage['type']) => void;
}

const Step4ApplyPatch: React.FC<Step4ApplyPatchProps> = ({
  splitDiffs, isLoading, projectRoot, initialSplitLineLimit, onAction, onAddLog
}) => {
  const [appliedParts, setAppliedParts] = useState<boolean[]>([]);
  const [copyButtonTexts, setCopyButtonTexts] = useState<string[]>([]);

  useEffect(() => {
    setAppliedParts(new Array(splitDiffs.length).fill(false));
    setCopyButtonTexts(new Array(splitDiffs.length).fill('Copy'));
  }, [splitDiffs]);

  const getLineMetricClass = (lineCount: number): string => {
    const limit = initialSplitLineLimit > 0 ? initialSplitLineLimit : Infinity; // If limit is 0, consider it infinite (no color warning)
    if (limit === Infinity) return 'bg-green-100 dark:bg-green-700';

    const orangeThreshold = Math.min(limit * 1.1, limit + 100);
    const redThreshold = Math.min(limit * 1.3, limit + 200);
    
    if (lineCount > redThreshold) return 'bg-red-100 dark:bg-red-700 text-red-800 dark:text-red-100';
    if (lineCount > orangeThreshold) return 'bg-orange-100 dark:bg-orange-600 text-orange-800 dark:text-orange-100';
    return 'bg-green-100 dark:bg-green-700 text-green-800 dark:text-green-100';
  };

  const copyDiffToClipboard = async (diffContent: string, index: number) => {
    if (!diffContent) return;
    try {
      await navigator.clipboard.writeText(diffContent);
      setCopyButtonTexts(prev => prev.map((text, i) => i === index ? 'Copied! ✅' : text));
      setTimeout(() => {
        setCopyButtonTexts(prev => prev.map((text, i) => i === index ? (appliedParts[i] ? 'Copy ✅' : 'Copy') : text));
      }, 2000);
    } catch (err) {
      onAddLog(`Failed to copy diff part ${index + 1}: ${err}`, 'error');
      setCopyButtonTexts(prev => prev.map((text, i) => i === index ? 'Failed!' : text));
       setTimeout(() => {
        setCopyButtonTexts(prev => prev.map((text, i) => i === index ? (appliedParts[i] ? 'Copy ✅' : 'Copy') : text));
      }, 2000);
    }
  };

  const handleApplyPart = (diffPart: string, index: number) => {
    onAction('applySinglePatchPart', { diffPart, index, markAsApplied: () => {
      setAppliedParts(prev => prev.map((s, i) => i === index ? true : s));
    }});
  };

  if (isLoading) {
    return <div className="p-6 text-gray-600 dark:text-gray-300 flex-grow flex justify-center items-center">Loading split diffs...</div>;
  }
  
  if (!splitDiffs || splitDiffs.length === 0) {
    return <div className="p-6 text-gray-500 dark:text-gray-400 flex-grow flex justify-center items-center">No diff parts to display. Go to Step 3 to prepare a diff.</div>;
  }

  return (
    <div className="p-6 flex flex-col h-full dark:bg-gray-900 dark:text-gray-200">
      <h2 className="text-xl font-semibold text-gray-800 dark:text-gray-100 mb-4">Step 4: Apply Patch Parts</h2>
      <p className="text-gray-600 dark:text-gray-400 mb-2 text-xs">
        The diff has been split into {splitDiffs.length} part(s). Review and apply each part to your project files.
      </p>
      <div className="flex-grow overflow-y-auto space-y-6 pr-2">
        {splitDiffs.map((diff, index) => (
          <div key={index} className={`border border-gray-300 dark:border-gray-700 rounded-md p-4 shadow-sm ${appliedParts[index] ? 'bg-green-50 dark:bg-green-800' : 'bg-gray-50 dark:bg-gray-800'}`}>
            <div className="flex justify-between items-center mb-2">
              <h3 className="text-lg font-medium text-gray-700 dark:text-gray-200">Part {index + 1} of {splitDiffs.length}</h3>
              <div className="flex items-center space-x-2">
                <button
                  onClick={() => copyDiffToClipboard(diff, index)}
                  className="px-3 py-1 bg-gray-200 dark:bg-gray-600 text-gray-700 dark:text-gray-200 text-xs font-semibold rounded-md hover:bg-gray-300 dark:hover:bg-gray-500"
                >
                  {copyButtonTexts[index]}
                </button>
                <button
                  onClick={() => handleApplyPart(diff, index)}
                  disabled={appliedParts[index]}
                  className="px-3 py-1 bg-blue-500 text-white text-xs font-semibold rounded-md hover:bg-blue-600 disabled:bg-gray-400 dark:disabled:bg-gray-600"
                >
                  {appliedParts[index] ? 'Applied' : 'Apply this Part'}
                </button>
              </div>
            </div>
            <div className="text-gray-600 dark:text-gray-400 text-xs mb-2 space-x-2">
              <span className={`inline-block px-2 py-0.5 rounded-full text-xs ${getLineMetricClass(diff.split('\n').length)}`}>
                {diff.split('\n').length} lines
              </span>
              <span className="inline-block px-2 py-0.5 bg-blue-100 dark:bg-blue-700 text-blue-800 dark:text-blue-100 rounded-full text-xs">
                {(diff.match(/^diff --git/gm) || []).length} file(s)
              </span>
              <span className="inline-block px-2 py-0.5 bg-purple-100 dark:bg-purple-700 text-purple-800 dark:text-purple-100 rounded-full text-xs">
                {(diff.match(/^@@ .* @@/gm) || []).length} hunk(s)
              </span>
            </div>
            <textarea
              value={diff}
              rows={10}
              readOnly
              className="w-full p-2 border border-gray-200 dark:border-gray-600 rounded-md bg-white dark:bg-gray-700 font-mono text-xs dark:text-gray-200"
              style={{ minHeight: '150px' }}
            />
          </div>
        ))}
      </div>
       <div className="mt-6 flex-shrink-0">
        <button
          onClick={() => onAction('finishPatching')}
          className="px-6 py-2 bg-green-500 text-white font-semibold rounded-md hover:bg-green-600"
        >
          Finish Patching
        </button>
      </div>
    </div>
  );
};

export default Step4ApplyPatch;