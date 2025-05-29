export interface FileNode {
    name: string;
    path: string;
    relPath: string; // Path relative to selected root, forward slashes
    isDir: boolean;
    children?: FileNode[];
    isGitignored: boolean;
    isCustomIgnored: boolean;
    // UI specific state, managed by React
    excluded?: boolean; 
    expanded?: boolean; 
  }
  
  export interface AppSettings {
    customIgnoreRules: string;
    customPromptRules: string;
  }
  
  export interface LogMessage {
    message: string;
    type: 'info' | 'error' | 'warn' | 'success' | 'debug';
    timestamp: string;
  }
  
  export interface Step {
    id: number;
    title: string;
    completed: boolean;
    description: string;
  }
  
  export interface GenerationProgressPayload {
      current: number;
      total: number;
  }
  
  // Event Payloads from Backend (match Rust structs)
  export interface ShotgunContextGeneratedPayload {
      context: string;
  }
  export interface ShotgunErrorPayload {
      error: string;
  }
  export interface ProjectFilesChangedPayload {
      rootDir: string;
  }
  export interface WatcherErrorPayload {
      error: string;
  }