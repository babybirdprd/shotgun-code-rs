"use client";
import React, { useState, useCallback } from 'react';
import { Step, FileNode, LogMessage } from '@/lib/types';
import FileTree from './FileTree';
import CustomRulesModal from './CustomRulesModal';
import { invoke } from '@tauri-apps/api/core';

interface LeftSidebarProps {
  currentStep: number;
  steps: Step[];
  projectRoot: string;
  fileTreeNodes: FileNode[];
  useGitignore: boolean;
  useCustomIgnore: boolean;
  loadingError: string;
  onNavigate: (stepId: number) => void;
  onSelectFolder: () => void;
  onToggleGitignore: (enabled: boolean) => void;
  onToggleCustomIgnore: (enabled: boolean) => void;
  onToggleExclude: (node: FileNode) => void;
  onToggleExpand: (nodePath: string) => void; // New prop
  onCustomRulesUpdated: (ruleType: 'ignore' | 'prompt', newRules: string) => void;
  onAddLog: (message: string, type?: LogMessage['type']) => void;
}

const LeftSidebar: React.FC<LeftSidebarProps> = (props) => {
  const {
    currentStep, steps, projectRoot, fileTreeNodes, useGitignore, useCustomIgnore, loadingError,
    onNavigate, onSelectFolder, onToggleGitignore, onToggleCustomIgnore, onToggleExclude, onToggleExpand,
    onCustomRulesUpdated, onAddLog
  } = props;

  const [isCustomRulesModalVisible, setIsCustomRulesModalVisible] = useState(false);
  const [currentCustomRulesForModal, setCurrentCustomRulesForModal] = useState('');

  const openCustomRulesModal = async () => {
    try {
      const rules = await invoke<string>('get_custom_ignore_rules');
      setCurrentCustomRulesForModal(rules);
      setIsCustomRulesModalVisible(true);
    } catch (error: any) {
      onAddLog(`Error fetching custom ignore rules: ${error.toString()}`, 'error');
      setCurrentCustomRulesForModal("# Error loading rules. Check logs.");
      setIsCustomRulesModalVisible(true);
    }
  };

  const handleSaveCustomRules = (newRules: string) => {
    onCustomRulesUpdated('ignore', newRules);
    setIsCustomRulesModalVisible(false);
  };

  const canNavigateToStep = (stepId: number): boolean => {
    if (stepId === currentStep) return true;
    const targetStep = steps.find(s => s.id === stepId);
    if (!targetStep) return false;
    if (targetStep.completed) return true;
    
    let firstUncompletedStepId = -1;
    for (const step of steps) {
        if (!step.completed) {
            firstUncompletedStepId = step.id;
            break;
        }
    }
    return stepId === firstUncompletedStepId || (firstUncompletedStepId === -1 && targetStep.id > currentStep);
  };

  return (
    <>
      <CustomRulesModal
        isVisible={isCustomRulesModalVisible}
        initialRules={currentCustomRulesForModal}
        title="Edit Custom Ignore Rules"
        ruleType="ignore"
        onSave={handleSaveCustomRules}
        onCancel={() => setIsCustomRulesModalVisible(false)}
      />
      <aside className="w-72 md:w-80 lg:w-96 bg-gray-50 dark:bg-gray-800 p-4 border-r border-gray-200 dark:border-gray-700 overflow-y-auto flex flex-col flex-shrink-0">
        <div className="mb-6">
          <button 
            onClick={onSelectFolder}
            className="w-full px-4 py-2 mb-2 bg-blue-600 text-white font-semibold rounded-md hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-opacity-50"
          >
            Select Project Folder
          </button>
          {projectRoot && <div className="text-xs text-gray-600 dark:text-gray-400 mb-2 break-all">Selected: {projectRoot}</div>}
          
          {projectRoot && (
            <div className="mb-2 space-y-1">
              <label className="flex items-center text-sm text-gray-700 dark:text-gray-300" title="Uses .gitignore file if present in the project folder">
                <input 
                  type="checkbox" 
                  checked={useGitignore}
                  onChange={(e) => onToggleGitignore(e.target.checked)}
                  className="form-checkbox h-4 w-4 text-blue-600 rounded border-gray-300 dark:border-gray-600 focus:ring-blue-500 mr-2 bg-white dark:bg-gray-700"
                />
                Use .gitignore rules
              </label>
              <label className="flex items-center text-sm text-gray-700 dark:text-gray-300" title="Uses globally configured custom ignore rules">
                <input
                  type="checkbox"
                  checked={useCustomIgnore}
                  onChange={(e) => onToggleCustomIgnore(e.target.checked)}
                  className="form-checkbox h-4 w-4 text-indigo-600 rounded border-gray-300 dark:border-gray-600 focus:ring-indigo-500 mr-2 bg-white dark:bg-gray-700"
                />
                Use custom rules
                <button onClick={openCustomRulesModal} title="Edit custom ignore rules" className="ml-2 p-0.5 hover:bg-gray-200 dark:hover:bg-gray-600 rounded text-xs">⚙️</button>
              </label>
            </div>
          )}

          <h2 className="text-lg font-semibold text-gray-700 dark:text-gray-200 mb-1 mt-3">Project Files</h2>
          <div className="border border-gray-300 dark:border-gray-600 rounded min-h-[200px] bg-white dark:bg-gray-900 text-sm overflow-auto max-h-[calc(50vh-50px)] p-1">
            {fileTreeNodes && fileTreeNodes.length > 0 ? (
              <FileTree 
                nodes={fileTreeNodes} 
                projectRoot={projectRoot}
                onToggleExclude={onToggleExclude}
                onToggleExpand={onToggleExpand}
              />
            ) : projectRoot && !loadingError ? (
              <p className="p-2 text-xs text-gray-500 dark:text-gray-400">Loading tree or tree is empty...</p>
            ) : !projectRoot ? (
              <p className="p-2 text-xs text-gray-500 dark:text-gray-400">Select a project folder to see files.</p>
            ) : null}
            {loadingError && <p className="p-2 text-xs text-red-500">{loadingError}</p>}
          </div>
        </div>

        {steps && steps.length > 0 && (
          <div className="mt-auto"> {/* Pushes steps to the bottom if space allows */}
            <h2 className="text-lg font-semibold text-gray-700 dark:text-gray-200 mb-2">Steps</h2>
            <div className="space-y-1">
              {steps.map(step => (
                <div key={step.id}>
                  <button
                    onClick={() => canNavigateToStep(step.id) && onNavigate(step.id)}
                    title={step.description}
                    className={`w-full text-left px-3 py-2 rounded-md text-sm font-medium flex justify-between items-center
                      ${currentStep === step.id ? 'bg-blue-100 dark:bg-blue-700 text-blue-700 dark:text-blue-100' : 
                        (step.completed ? 'bg-green-50 dark:bg-green-700 text-green-700 dark:text-green-100 hover:bg-green-100 dark:hover:bg-green-600' : 
                        'text-gray-600 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700')}
                      ${canNavigateToStep(step.id) ? 'cursor-pointer' : 'cursor-not-allowed opacity-60'}`}
                    disabled={!canNavigateToStep(step.id)}
                  >
                    <span>{step.id}. {step.title}</span>
                    {currentStep === step.id ? <span className="text-blue-500 dark:text-blue-300 text-xl">•</span> :
                     step.completed ? <svg className="w-4 h-4 text-green-500 dark:text-green-300" fill="currentColor" viewBox="0 0 20 20"><path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd"></path></svg> : null}
                  </button>
                </div>
              ))}
            </div>
          </div>
        )}
      </aside>
    </>
  );
};

export default LeftSidebar;