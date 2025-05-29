"use client";
import React, { useState, useEffect, useCallback, useRef } from 'react';
import HorizontalStepper from './HorizontalStepper';
import LeftSidebar from './LeftSidebar';
import CentralPanel from './CentralPanel';
import BottomConsole from './BottomConsole';
import { invoke } from '@tauri-apps/api/core';
import { listen, Event as TauriEvent } from '@tauri-apps/api/event';

import { 
    FileNode, AppSettings, LogMessage, Step, GenerationProgressPayload,
    ShotgunContextGeneratedPayload, ShotgunErrorPayload, ProjectFilesChangedPayload, WatcherErrorPayload
} from '@/lib/types';

// Debounce utility
function debounce<F extends (...args: any[]) => any>(func: F, waitFor: number) {
  let timeoutId: ReturnType<typeof setTimeout> | null = null;
  const debounced = (...args: Parameters<F>) => {
    if (timeoutId !== null) {
      clearTimeout(timeoutId);
    }
    timeoutId = setTimeout(() => func(...args), waitFor);
  };
  return debounced;
}


const MainLayout: React.FC = () => {
  const [currentStep, setCurrentStep] = useState<number>(1);
  const [steps, setSteps] = useState<Step[]>([
    { id: 1, title: 'Prepare Context', completed: false, description: 'Select project, configure, and generate context.' },
    { id: 2, title: 'Compose Prompt', completed: false, description: 'Write your LLM prompt using the context.' },
    { id: 3, title: 'Prepare Diff', completed: false, description: 'Paste LLM diff and prepare for application.' },
    { id: 4, title: 'Apply Patch', completed: false, description: 'Review and apply the generated patch.' },
  ]);

  const [logMessages, setLogMessages] = useState<LogMessage[]>([]);
  const [projectRoot, setProjectRoot] = useState<string>('');
  const [fileTree, setFileTree] = useState<FileNode[]>([]);
  const [loadingError, setLoadingError] = useState<string>('');
  
  const [useGitignore, setUseGitignore] = useState<boolean>(true);
  const [useCustomIgnore, setUseCustomIgnore] = useState<boolean>(true);
  
  const [shotgunPromptContext, setShotgunPromptContext] = useState<string>('');
  const [isGeneratingContext, setIsGeneratingContext] = useState<boolean>(false);
  const [generationProgress, setGenerationProgress] = useState<GenerationProgressPayload>({ current: 0, total: 0 });

  const [userTask, setUserTask] = useState<string>('');
  const [rulesContent, setRulesContent] = useState<string>('');
  const [finalPrompt, setFinalPrompt] = useState<string>('');

  const [shotgunGitDiff, setShotgunGitDiff] = useState<string>('');
  const [splitLineLimit, setSplitLineLimit] = useState<number>(500);
  const [splitDiffs, setSplitDiffs] = useState<string[]>([]);
  const [isLoadingSplitDiffs, setIsLoadingSplitDiffs] = useState<boolean>(false);

  // const centralPanelRef = useRef<any>(null); // If CentralPanel exposes methods via useImperativeHandle
  const isResizingConsole = useRef<boolean>(false);
  const [currentConsoleHeight, setCurrentConsoleHeight] = useState<number>(150);


  const addLog = useCallback((message: string, type: LogMessage['type'] = 'info') => {
    console.log(`[${type.toUpperCase()}] ${message}`); 
    setLogMessages(prev => [...prev.slice(-200), { message, type, timestamp: new Date().toLocaleTimeString() }]);
  }, []);

  const requestContextMenuGeneration = useCallback(async () => {
    if (!projectRoot) {
      addLog("Cannot generate context: No project root selected.", "warn");
      setShotgunPromptContext('');
      setIsGeneratingContext(false);
      return;
    }
    addLog("Requesting shotgun context generation...");
    setIsGeneratingContext(true);
    setGenerationProgress({ current: 0, total: 0 });
    
    const getExcludedPathsRecursive = (nodes: FileNode[]): string[] => {
        let excluded: string[] = [];
        for (const node of nodes) {
            if (node.excluded) { 
                excluded.push(node.relPath);
            } else if (node.isDir && node.children) { 
                excluded = excluded.concat(getExcludedPathsRecursive(node.children));
            }
        }
        return Array.from(new Set(excluded));
    };
    const excludedPathsList = getExcludedPathsRecursive(fileTree);

    addLog(`Excluded paths for generation: ${JSON.stringify(excludedPathsList)}`, 'debug');

    try {
      await invoke('request_shotgun_context_generation', {
        rootDir: projectRoot,
        excludedPaths: excludedPathsList,
      });
    } catch (err: any) {
      addLog(`Error requesting context generation: ${err.toString()}`, 'error');
      setShotgunPromptContext(`Error: ${err.toString()}`);
      setIsGeneratingContext(false);
    }
  }, [projectRoot, fileTree, addLog]);

  const debouncedRequestContextMenuGeneration = useCallback(debounce(requestContextMenuGeneration, 750), [requestContextMenuGeneration]);

  const loadFileTree = useCallback(async (dirPath: string) => {
    if (!dirPath) return;
    addLog(`Loading file tree for: ${dirPath}`);
    setLoadingError('');
    try {
      const treeData = await invoke<FileNode[]>('list_files', { dirPath });
      const initializeNodeUI = (nodes: FileNode[], parentPath: string | null = null): FileNode[] => {
          return nodes.map(node => ({
              ...node,
              expanded: node.isDir ? (parentPath === null) : false, 
              excluded: false, 
              children: node.children ? initializeNodeUI(node.children, node.path) : undefined,
          }));
      };
      setFileTree(initializeNodeUI(treeData));
      addLog(`File tree loaded. Root items: ${treeData.length}`);
      // Context generation is now triggered by useEffect watching fileTree, useGitignore, etc.
    } catch (err: any) {
      addLog(`Error loading file tree: ${err.toString()}`, 'error');
      setLoadingError(`Failed to load file tree: ${err.toString()}`);
      setFileTree([]);
    }
  }, [addLog]); // Removed currentStep and debouncedRequest from deps, it's called by other effects

  const selectProjectFolderHandler = async () => {
    try {
      const selected = await invoke<string>('select_directory');
      if (selected) {
        if (projectRoot && projectRoot !== "") { 
            await invoke('stop_file_watcher').catch(e => addLog(`Error stopping old watcher: ${e}`, 'warn'));
        }
        setProjectRoot(selected); // This will trigger the useEffect for starting watcher
        addLog(`Project folder selected: ${selected}`);
        setFileTree([]); 
        setShotgunPromptContext('');
        setIsGeneratingContext(false);
        setLoadingError('');
        setSteps(prev => prev.map(s => ({ ...s, completed: false })));
        setCurrentStep(1);
        await loadFileTree(selected); 
        // Watcher started by useEffect watching projectRoot
      }
    } catch (err: any) {
      addLog(`Error selecting directory: ${err.toString()}`, 'error');
      setLoadingError(`Failed to select directory: ${err.toString()}`);
    }
  };

  const toggleNodeExpansion = useCallback((nodePath: string) => {
    const toggleRecursively = (nodes: FileNode[]): FileNode[] => {
        return nodes.map(node => {
            if (node.path === nodePath) {
                return { ...node, expanded: !node.expanded };
            }
            if (node.children) {
                return { ...node, children: toggleRecursively(node.children) };
            }
            return node;
        });
    };
    setFileTree(prevTree => toggleRecursively(prevTree));
  }, []);

  const toggleNodeExclusion = useCallback((nodeToToggle: FileNode) => {
    const toggleRecursively = (nodes: FileNode[]): FileNode[] => {
        return nodes.map(node => {
            if (node.path === nodeToToggle.path) {
                 addLog(`Toggled exclusion for ${node.name} to ${!node.excluded}`, 'debug');
                return { ...node, excluded: !node.excluded };
            }
            if (node.children) {
                return { ...node, children: toggleRecursively(node.children) };
            }
            return node;
        });
    };
    setFileTree(prevTree => {
        const newTree = toggleRecursively(prevTree);
        // Context regeneration is handled by useEffect watching fileTree
        return newTree;
    });
  }, [addLog]);


  useEffect(() => {
    let unlistenContextGeneratedFn: (() => void) | undefined;
    let unlistenContextErrorFn: (() => void) | undefined;
    let unlistenProgressFn: (() => void) | undefined;
    let unlistenFileChangesFn: (() => void) | undefined;
    let unlistenWatcherErrorFn: (() => void) | undefined;

    const setupEventListeners = async () => {
        unlistenContextGeneratedFn = await listen('shotgunContextGenerated', (event: TauriEvent<ShotgunContextGeneratedPayload>) => {
            addLog(`Context generated (${event.payload.context.length} chars).`, 'success');
            setShotgunPromptContext(event.payload.context);
            setIsGeneratingContext(false);
            setSteps(prev => prev.map(s => s.id === 1 ? { ...s, completed: true } : s));
        });
        unlistenContextErrorFn = await listen('shotgunContextError', (event: TauriEvent<ShotgunErrorPayload>) => {
            addLog(`Error generating context: ${event.payload.error}`, 'error');
            setShotgunPromptContext(`Error: ${event.payload.error}`);
            setIsGeneratingContext(false);
        });
        unlistenProgressFn = await listen('shotgunContextGenerationProgress', (event: TauriEvent<GenerationProgressPayload>) => {
            setGenerationProgress(event.payload);
        });
        unlistenFileChangesFn = await listen('projectFilesChanged', (event: TauriEvent<ProjectFilesChangedPayload>) => {
            if (event.payload.rootDir === projectRoot && projectRoot !== "") { 
                addLog(`File change detected in ${projectRoot}. Reloading file tree.`, 'info');
                loadFileTree(projectRoot); // This will trigger context regeneration via its own effect
            }
        });
        unlistenWatcherErrorFn = await listen('shotgunWatcherError', (event: TauriEvent<WatcherErrorPayload>) => {
            addLog(`File watcher error: ${event.payload.error}`, 'error');
        });
    };
    
    setupEventListeners();

    (async () => {
        try {
            const prRules = await invoke<string>('get_custom_prompt_rules');
            setRulesContent(prRules); 
        } catch (e: any) {
            addLog(`Error loading initial prompt rules: ${e.toString()}`, 'error');
        }
    })();

    return () => {
      unlistenContextGeneratedFn?.();
      unlistenContextErrorFn?.();
      unlistenProgressFn?.();
      unlistenFileChangesFn?.();
      unlistenWatcherErrorFn?.();
    };
  }, [projectRoot, loadFileTree, addLog]); // Removed addLog from here as it's stable due to useCallback

  useEffect(() => { // Start/Stop watcher when projectRoot changes
    if (projectRoot) {
        invoke('start_file_watcher', { rootDir: projectRoot })
            .then(() => addLog(`File watcher started for ${projectRoot}`, 'info'))
            .catch(e => addLog(`Error starting watcher for ${projectRoot}: ${e}`, 'error'));
        return () => {
            invoke('stop_file_watcher')
                .then(() => addLog(`File watcher stopped for ${projectRoot}`, 'info'))
                .catch(e => addLog(`Error stopping watcher for ${projectRoot}: ${e}`, 'error'));
        };
    }
  }, [projectRoot, addLog]);


  useEffect(() => { 
    if (projectRoot && fileTree.length > 0) { // Only trigger if there's a project and tree
        debouncedRequestContextMenuGeneration();
    } else if (!projectRoot) { // Clear context if project root is removed
        setShotgunPromptContext('');
        setIsGeneratingContext(false);
        setGenerationProgress({current: 0, total: 0});
    }
  }, [useGitignore, useCustomIgnore, fileTree, projectRoot, debouncedRequestContextMenuGeneration]);


  const navigateToStep = (stepId: number) => {
    const targetStep = steps.find(s => s.id === stepId);
    if (!targetStep) return;

    if (targetStep.completed || stepId === currentStep) {
      setCurrentStep(stepId);
      return;
    }
    
    let canProceed = true;
    for (let i = 0; i < steps.length; i++) {
        if (steps[i].id < stepId && !steps[i].completed) {
            canProceed = false;
            addLog(`Please complete Step ${steps[i].id} before proceeding to Step ${stepId}.`, 'warn');
            break;
        }
    }
    if (canProceed) {
        setCurrentStep(stepId);
    }
  };

  const handleStepAction = async (actionName: string, payload?: any) => {
    addLog(`Action: ${actionName} from Step ${currentStep}`, 'info');
    const currentStepObj = steps.find(s => s.id === currentStep);

    const completeCurrentStep = () => {
        if (currentStepObj) {
            setSteps(prev => prev.map(s => s.id === currentStep ? { ...s, completed: true } : s));
        }
    };

    switch (actionName) {
      case 'composePrompt': 
        if (payload && payload.finalPrompt) {
          setFinalPrompt(payload.finalPrompt);
          completeCurrentStep();
          navigateToStep(currentStep + 1);
          addLog("Prompt composed, ready for Step 3.", "success");
        } else {
          addLog("Composition failed: No prompt data received.", "error");
        }
        break;
      case 'executePromptAndSplitDiff': 
        if (payload && typeof payload.gitDiff === 'string' && typeof payload.lineLimit === 'number' && payload.lineLimit >= 0) { 
          setShotgunGitDiff(payload.gitDiff);
          setSplitLineLimit(payload.lineLimit);
          setIsLoadingSplitDiffs(true);
          try {
            const result = await invoke<string[]>('split_shotgun_diff', {
              diffText: payload.gitDiff,
              lineLimit: payload.lineLimit,
            });
            setSplitDiffs(result);
            addLog(`Diff prepared. ${result.length} part(s).`, 'success');
            completeCurrentStep();
            navigateToStep(currentStep + 1);
          } catch (err: any) {
            addLog(`Error preparing diff: ${err.toString()}`, 'error');
            setSplitDiffs([]);
          } finally {
            setIsLoadingSplitDiffs(false);
          }
        } else {
          addLog("Invalid payload for preparing diff. Ensure gitDiff is a string and lineLimit is a non-negative number.", 'error');
        }
        break;
      case 'applySinglePatchPart': 
        if (payload && payload.diffPart && projectRoot) {
            addLog(`Applying patch part...`, 'info');
            try {
                await invoke('apply_patch_string_to_project', {
                    projectRoot: projectRoot,
                    diffString: payload.diffPart,
                });
                addLog(`Patch part applied successfully. File tree will refresh.`, 'success');
                if (payload.markAsApplied) payload.markAsApplied(); // Callback to update UI in Step4
                // File watcher should pick up changes and trigger tree reload via projectFilesChanged event
            } catch (err: any) {
                addLog(`Error applying patch part: ${err.toString()}`, 'error');
            }
        }
        break;
      case 'patchAppliedSuccessfully': 
        if (projectRoot) loadFileTree(projectRoot);
        break;
      case 'finishPatching': 
        completeCurrentStep();
        addLog("Patching process finished by user.", "success");
        break;
      default:
        addLog(`Unknown action: ${actionName}`, 'warn');
    }
  };

  const handleToggleGitignore = async (value: boolean) => {
    setUseGitignore(value);
    try {
      await invoke('set_use_gitignore', { enabled: value });
      addLog(`.gitignore usage set to ${value}.`);
    } catch (e: any) {
      addLog(`Error setting .gitignore usage: ${e.toString()}`, 'error');
    }
  };

  const handleToggleCustomIgnore = async (value: boolean) => {
    setUseCustomIgnore(value);
     try {
      await invoke('set_use_custom_ignore', { enabled: value });
      addLog(`Custom ignore rules usage set to ${value}.`);
    } catch (e: any) {
      addLog(`Error setting custom ignore usage: ${e.toString()}`, 'error');
    }
  };
  
  const handleCustomRulesUpdated = async (ruleType: 'ignore' | 'prompt', newRules: string) => {
    if (ruleType === 'ignore') {
        try {
            await invoke('set_custom_ignore_rules', { rules: newRules });
            addLog("Custom ignore rules updated and saved.", "success");
            if (projectRoot) await loadFileTree(projectRoot); 
        } catch (e: any) {
            addLog(`Error saving custom ignore rules: ${e.toString()}`, 'error');
        }
    } else if (ruleType === 'prompt') {
        try {
            await invoke('set_custom_prompt_rules', { rules: newRules });
            setRulesContent(newRules); 
            addLog("Custom prompt rules updated and saved.", "success");
        } catch (e: any) {
            addLog(`Error saving custom prompt rules: ${e.toString()}`, 'error');
        }
    }
  };

  const handleMouseDownResize = (e: React.MouseEvent) => {
    isResizingConsole.current = true;
    document.addEventListener('mousemove', handleMouseMoveResize);
    document.addEventListener('mouseup', handleMouseUpResize);
    e.preventDefault();
  };

  const handleMouseMoveResize = useCallback((e: MouseEvent) => {
    if (!isResizingConsole.current) return;
    const newHeight = window.innerHeight - e.clientY;
    const minHeight = 50;
    const maxHeight = window.innerHeight * 0.7;
    setCurrentConsoleHeight(Math.max(minHeight, Math.min(newHeight, maxHeight)));
  }, []);

  const handleMouseUpResize = useCallback(() => {
    isResizingConsole.current = false;
    document.removeEventListener('mousemove', handleMouseMoveResize);
    document.removeEventListener('mouseup', handleMouseUpResize);
  }, [handleMouseMoveResize]);


  return (
    <div className="flex flex-col h-screen bg-gray-100 dark:bg-black">
      <HorizontalStepper currentStep={currentStep} steps={steps} onNavigate={navigateToStep} />
      <div className="flex flex-1 overflow-hidden">
        <LeftSidebar
          currentStep={currentStep}
          steps={steps}
          projectRoot={projectRoot}
          fileTreeNodes={fileTree}
          useGitignore={useGitignore}
          useCustomIgnore={useCustomIgnore}
          loadingError={loadingError}
          onNavigate={navigateToStep}
          onSelectFolder={selectProjectFolderHandler}
          onToggleGitignore={handleToggleGitignore}
          onToggleCustomIgnore={handleToggleCustomIgnore}
          onToggleExclude={toggleNodeExclusion}
          onToggleExpand={toggleNodeExpansion}
          onCustomRulesUpdated={handleCustomRulesUpdated} 
          onAddLog={addLog}
        />
        <CentralPanel
          // ref={centralPanelRef} // Only if CentralPanel uses forwardRef and useImperativeHandle
          currentStep={currentStep}
          shotgunPromptContext={shotgunPromptContext}
          isGeneratingContext={isGeneratingContext}
          projectRoot={projectRoot}
          generationProgress={generationProgress}
          userTask={userTask}
          rulesContent={rulesContent}
          finalPrompt={finalPrompt}
          shotgunGitDiff={shotgunGitDiff}
          splitLineLimitValue={splitLineLimit}
          splitDiffs={splitDiffs}
          isLoadingSplitDiffs={isLoadingSplitDiffs}
          onStepAction={handleStepAction}
          onUpdateUserTask={setUserTask}
          onUpdateRulesContent={setRulesContent}
          onUpdateFinalPrompt={setFinalPrompt}
          onUpdateShotgunGitDiff={setShotgunGitDiff}
          onUpdateSplitLineLimit={setSplitLineLimit}
          onAddLog={addLog}
        />
      </div>
      <div 
        onMouseDown={handleMouseDownResize}
        className="w-full h-2 bg-gray-300 dark:bg-gray-700 hover:bg-gray-400 dark:hover:bg-gray-600 cursor-row-resize select-none"
        title="Resize console height"
      />
      <BottomConsole logMessages={logMessages} height={currentConsoleHeight} />
    </div>
  );
};

export default MainLayout;