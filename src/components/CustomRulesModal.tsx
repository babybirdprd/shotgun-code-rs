"use client";
import React, { useState, useEffect } from 'react';

interface CustomRulesModalProps {
  isVisible: boolean;
  initialRules: string;
  title: string;
  ruleType: 'ignore' | 'prompt';
  onSave: (newRules: string) => void;
  onCancel: () => void;
}

const CustomRulesModal: React.FC<CustomRulesModalProps> = ({
  isVisible,
  initialRules,
  title,
  ruleType,
  onSave,
  onCancel,
}) => {
  const [editableRules, setEditableRules] = useState(initialRules);

  useEffect(() => {
    setEditableRules(initialRules);
  }, [initialRules, isVisible]);

  const descriptionText = ruleType === 'prompt'
    ? 'These rules provide specific instructions or pre-defined text for the AI. They will be included in the final prompt.'
    : 'These rules use .gitignore pattern syntax. They are applied globally when "Use custom rules" is checked.';

  if (!isVisible) return null;

  return (
    <div className="fixed inset-0 bg-gray-600 bg-opacity-75 overflow-y-auto h-full w-full z-50 flex justify-center items-center" onClick={onCancel}>
      <div className="relative mx-auto p-5 border w-full max-w-2xl shadow-lg rounded-md bg-white dark:bg-gray-800" onClick={e => e.stopPropagation()}>
        <div className="mt-3 text-center">
          <h3 className="text-lg leading-6 font-medium text-gray-900 dark:text-gray-100">{title}</h3>
          <div className="mt-2 px-7 py-3">
            <textarea 
              value={editableRules}
              onChange={(e) => setEditableRules(e.target.value)}
              rows={15}
              className="w-full p-2 border border-gray-300 dark:border-gray-600 rounded-md shadow-sm focus:ring-blue-500 focus:border-blue-500 text-sm font-mono bg-gray-50 dark:bg-gray-700 dark:text-gray-200"
              placeholder={ruleType === 'ignore' ? "Enter custom ignore patterns, one per line (e.g., *.log, node_modules/)" : "Enter custom prompt rules..."}
            ></textarea>
            <p className="text-xs text-gray-500 dark:text-gray-400 mt-1 text-left">{descriptionText}</p>
          </div>
          <div className="items-center px-4 py-3">
            <button
              onClick={() => onSave(editableRules)}
              className="px-4 py-2 bg-blue-500 text-white text-base font-medium rounded-md w-auto hover:bg-blue-600 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 mr-2"
            >
              Save
            </button>
            <button
              onClick={onCancel}
              className="px-4 py-2 bg-gray-200 text-gray-800 dark:bg-gray-600 dark:text-gray-200 text-base font-medium rounded-md w-auto hover:bg-gray-300 dark:hover:bg-gray-500 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-gray-400"
            >
              Cancel
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};

export default CustomRulesModal;