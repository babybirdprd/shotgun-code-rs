"use client";
import React from 'react';
import { FileNode } from '@/lib/types';

interface FileTreeProps {
  nodes: FileNode[];
  projectRoot: string; // For display or context if needed, actual paths are absolute
  depth?: number;
  onToggleExclude: (node: FileNode) => void;
  onToggleExpand: (nodePath: string) => void; // Pass node path to identify for expansion
}

const FileTree: React.FC<FileTreeProps> = ({ nodes, projectRoot, depth = 0, onToggleExclude, onToggleExpand }) => {
  if (!nodes || nodes.length === 0) {
    return null;
  }

  return (
    <ul className="file-tree list-none p-0">
      {nodes.map((node) => (
        <li key={node.path} className={`${node.excluded ? 'opacity-50' : ''}`}>
          <div
            className="node-item flex items-center cursor-default py-0.5 hover:bg-gray-200 dark:hover:bg-gray-700 rounded"
            style={{ paddingLeft: `${depth * 20}px` }}
          >
            {node.isDir ? (
              <span onClick={() => onToggleExpand(node.path)} className="toggler w-5 text-center cursor-pointer select-none">
                {node.expanded ? '▼' : '▶'}
              </span>
            ) : (
              <span className="item-spacer w-5 inline-block"></span>
            )}
            
            <input 
              type="checkbox" 
              checked={!node.excluded} 
              onChange={() => onToggleExclude(node)}
              className="exclude-checkbox mr-1.5 cursor-pointer form-checkbox h-3.5 w-3.5 text-blue-600 border-gray-300 rounded focus:ring-blue-500"
            />
            <span 
              onClick={() => node.isDir && onToggleExpand(node.path)} 
              className={`select-none text-sm ${node.isDir ? 'font-medium cursor-pointer' : ''} ${node.excluded ? 'line-through' : ''}`}
              title={node.relPath}
            >
              {node.name}
            </span>
          </div>
          {node.isDir && node.expanded && node.children && (
            <FileTree 
              nodes={node.children} 
              projectRoot={projectRoot}
              depth={depth + 1}
              onToggleExclude={onToggleExclude}
              onToggleExpand={onToggleExpand}
            />
          )}
        </li>
      ))}
    </ul>
  );
};

export default FileTree;