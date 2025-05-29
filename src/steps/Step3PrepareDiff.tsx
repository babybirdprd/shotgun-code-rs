"use client";
import React, { useState, useEffect, useMemo } from 'react';

interface Step3Props {
  initialGitDiff: string;
  initialSplitLineLimit: number;
  onUpdateShotgunGitDiff: (value: string) => void;
  onUpdateSplitLineLimit: (value: number) => void;
  onAction: (actionName: string, payload?: any) => void;
}

const Step3PrepareDiff: React.FC<Step3Props> = ({
  initialGitDiff, initialSplitLineLimit,
  onUpdateShotgunGitDiff, onUpdateSplitLineLimit, onAction
}) => {
  const [localGitDiff, setLocalGitDiff] = useState(initialGitDiff);
  const [localLineLimit, setLocalLineLimit] = useState(initialSplitLineLimit > 0 ? initialSplitLineLimit : 500);

  const diffInputLines = useMemo(() => localGitDiff ? localGitDiff.split('\n').length : 0, [localGitDiff]);

  useEffect(() => {
    setLocalGitDiff(initialGitDiff);
  }, [initialGitDiff]);

  useEffect(() => {
    if (initialSplitLineLimit > 0) {
      setLocalLineLimit(initialSplitLineLimit);
    } else if (localLineLimit <=0 && initialGitDiff === '') { // Reset to default if input cleared and was not default
        setLocalLineLimit(500);
    }
  }, [initialSplitLineLimit, initialGitDiff]); // Added initialGitDiff dependency

  // Debounce updates to parent
  useEffect(() => {
    const timer = setTimeout(() => {
      if (localGitDiff !== initialGitDiff) {
        onUpdateShotgunGitDiff(localGitDiff);
      }
    }, 300);
    return () => clearTimeout(timer);
  }, [localGitDiff, initialGitDiff, onUpdateShotgunGitDiff]);

  useEffect(() => {
    const timer = setTimeout(() => {
      if (localLineLimit > 0 && localLineLimit !== initialSplitLineLimit) {
        onUpdateSplitLineLimit(localLineLimit);
      }
    }, 300);
    return () => clearTimeout(timer);
  }, [localLineLimit, initialSplitLineLimit, onUpdateSplitLineLimit]);

  // Auto-adjust line limit based on input diff length
   useEffect(() => {
    if (localGitDiff && localGitDiff.trim() !== '') {
        const lines = localGitDiff.split('\n').length;
        // Only auto-adjust if current limit is default OR if it was previously auto-adjusted to old length
        if (localLineLimit === 500 || (localLineLimit !== lines && localLineLimit === (initialGitDiff?.split('\n').length || 0) )) {
            if (lines > 0 && lines !== localLineLimit) {
                setLocalLineLimit(lines);
            }
        }
    } else if ((!localGitDiff || localGitDiff.trim() === '') && localLineLimit !== 500) {
        setLocalLineLimit(500); // Reset to default if input is cleared
    }
  }, [localGitDiff, initialGitDiff]); // Removed localLineLimit from deps to avoid loop

  const handleSplitAndProceed = () => {
    if (!localGitDiff.trim() || localLineLimit <= 0) return;
    onAction('executePromptAndSplitDiff', { gitDiff: localGitDiff, lineLimit: localLineLimit });
  };

  const resetSplitLineLimit = () => {
    setLocalLineLimit(diffInputLines > 0 ? diffInputLines : 500);
  };

  return (
    <div className="p-6 flex flex-col h-full dark:bg-gray-900 dark:text-gray-200">
      <h2 className="text-xl font-semibold text-gray-800 dark:text-gray-100 mb-2">Step 3: Prepare Diff for Application</h2>
      <p className="text-gray-600 dark:text-gray-400 mb-4 text-sm">
        Paste the full <code className="bg-gray-200 dark:bg-gray-700 px-1 rounded">git diff</code> output from your LLM. This tool will help split it into smaller, manageable parts if needed.
      </p>
      
      <div className="mb-4">
        <label htmlFor="shotgun-git-diff-input" className="block text-sm font-bold text-gray-700 dark:text-gray-300 mb-1">Git Diff Output:</label>
        <textarea
          id="shotgun-git-diff-input"
          value={localGitDiff}
          onChange={(e) => setLocalGitDiff(e.target.value)}
          rows={15}
          className="w-full p-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500 text-sm font-mono bg-white dark:bg-gray-800 dark:text-gray-200"
          placeholder="Paste the git diff output here, e.g., diff --git a/file.txt b/file.txt..."
        />
      </div>

      <div className="mb-6">
        <label htmlFor="split-line-limit" className="block text-sm font-bold text-gray-700 dark:text-gray-300 mb-1">Approx. Lines per Split Part:</label>
        <p className="text-gray-600 dark:text-gray-400 mb-2 text-xs">
          ⓘ Splits the diff into parts, each around this many lines. Hunks are kept intact.
          Set to total lines (or 0) to not split.
        </p>
        <input
          type="number"
          id="split-line-limit"
          value={localLineLimit}
          onChange={(e) => setLocalLineLimit(parseInt(e.target.value, 10) || 0)}
          min="0" 
          step="50"
          className="w-1/4 p-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500 text-sm bg-white dark:bg-gray-800 dark:text-gray-200"
        />
        <p className="text-gray-600 dark:text-gray-400 mb-2 text-xs mt-2">
          Total lines in input: {diffInputLines}.
          <button onClick={resetSplitLineLimit} className="ml-2 text-blue-500 hover:underline text-xs">(Reset limit to total lines)</button>
        </p>
      </div>

      <button
        onClick={handleSplitAndProceed}
        disabled={!localGitDiff.trim()}
        className="px-6 py-2 bg-blue-600 text-white font-semibold rounded-md hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-opacity-50 self-start disabled:bg-gray-400 dark:disabled:bg-gray-600"
      >
        {localLineLimit === diffInputLines || localLineLimit === 0 ? 'Proceed to Apply' : 'Split Diff & Proceed to Apply'}
      </button>
    </div>
  );
};

export default Step3PrepareDiff;