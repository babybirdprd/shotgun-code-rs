"use client";
import React from 'react';
import { FileNode, Step, GenerationProgressPayload, LogMessage } from '@/lib/types';

import Step1PrepareContext from '../steps/Step1PrepareContext';
import Step2ComposePrompt from '../steps/Step2ComposePrompt';
import Step3PrepareDiff from '../steps/Step3PrepareDiff';
import Step4ApplyPatch from '../steps/Step4ApplyPatch';

interface CentralPanelProps {
  currentStep: number;
  shotgunPromptContext: string;
  isGeneratingContext: boolean;
  projectRoot: string;
  generationProgress: GenerationProgressPayload;
  userTask: string;
  rulesContent: string;
  finalPrompt: string;
  shotgunGitDiff: string; // For Step3 input
  splitLineLimitValue: number; // For Step3 input
  splitDiffs: string[]; // For Step4 input
  isLoadingSplitDiffs: boolean; // For Step4
  onStepAction: (actionName: string, payload?: any) => void;
  onUpdateUserTask: (value: string) => void;
  onUpdateRulesContent: (value: string) => void;
  onUpdateFinalPrompt: (value: string) => void;
  onUpdateShotgunGitDiff: (value: string) => void; // For Step3
  onUpdateSplitLineLimit: (value: number) => void; // For Step3
  onAddLog: (message: string, type?: LogMessage['type']) => void; // For Step4
}

const CentralPanel: React.FC<CentralPanelProps> = React.forwardRef((props, ref) => {
  const {
    currentStep, shotgunPromptContext, isGeneratingContext, projectRoot, generationProgress,
    userTask, rulesContent, finalPrompt, shotgunGitDiff, splitLineLimitValue, splitDiffs, isLoadingSplitDiffs,
    onStepAction, onUpdateUserTask, onUpdateRulesContent, onUpdateFinalPrompt,
    onUpdateShotgunGitDiff, onUpdateSplitLineLimit, onAddLog
  } = props;

  // React.useImperativeHandle(ref, () => ({
  //   // Expose methods if MainLayout needs to call into CentralPanel/its children directly
  // }));

  return (
    <main className="flex-1 p-0 overflow-y-auto bg-white dark:bg-gray-900 relative">
      {currentStep === 1 && (
        <Step1PrepareContext
          generatedContext={shotgunPromptContext}
          isLoadingContext={isGeneratingContext}
          projectRoot={projectRoot}
          generationProgress={generationProgress}
          onAction={(actionName, payload) => onStepAction(actionName, payload)}
        />
      )}
      {currentStep === 2 && (
        <Step2ComposePrompt
          fileListContext={shotgunPromptContext} // This is the generated context
          userTask={userTask}
          rulesContent={rulesContent}
          finalPrompt={finalPrompt}
          onUpdateUserTask={onUpdateUserTask}
          onUpdateRulesContent={onUpdateRulesContent}
          onUpdateFinalPrompt={onUpdateFinalPrompt}
          onAction={(actionName, payload) => onStepAction(actionName, payload)}
          onAddLog={onAddLog}
        />
      )}
      {currentStep === 3 && (
        <Step3PrepareDiff
          initialGitDiff={shotgunGitDiff}
          initialSplitLineLimit={splitLineLimitValue}
          onUpdateShotgunGitDiff={onUpdateShotgunGitDiff}
          onUpdateSplitLineLimit={onUpdateSplitLineLimit}
          onAction={(actionName, payload) => onStepAction(actionName, payload)}
        />
      )}
      {currentStep === 4 && (
        <Step4ApplyPatch
          splitDiffs={splitDiffs}
          isLoading={isLoadingSplitDiffs}
          projectRoot={projectRoot}
          onAction={(actionName, payload) => onStepAction(actionName, payload)}
          onAddLog={onAddLog}
          initialSplitLineLimit={splitLineLimitValue}
        />
      )}
    </main>
  );
});

CentralPanel.displayName = 'CentralPanel';
export default CentralPanel;