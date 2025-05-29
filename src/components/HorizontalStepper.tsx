"use client";
import React from 'react';
import { Step } from '@/lib/types';

interface HorizontalStepperProps {
  currentStep: number;
  steps: Step[];
  onNavigate: (stepId: number) => void;
}

const HorizontalStepper: React.FC<HorizontalStepperProps> = ({ currentStep, steps, onNavigate }) => {
  const canNavigateToStep = (stepId: number): boolean => {
    if (stepId === currentStep) return true; // Can always "navigate" to current step
    const targetStep = steps.find(s => s.id === stepId);
    if (!targetStep) return false;
    if (targetStep.completed) return true; // Can navigate to any completed step

    // Can navigate to the *next* uncompleted step if all previous are complete
    let firstUncompletedStepId = -1;
    for (const step of steps) {
        if (!step.completed) {
            firstUncompletedStepId = step.id;
            break;
        }
    }
    // If all steps are completed, firstUncompletedStepId will remain -1
    // or if targetStep is the first uncompleted one
    return stepId === firstUncompletedStepId || (firstUncompletedStepId === -1 && targetStep.id > currentStep);
  };

  return (
    <nav className="bg-white shadow-md sticky top-0 z-10">
      <div className="container mx-auto px-4 py-3">
        <ol className="flex items-center justify-between">
          {steps.map((step, index) => (
            <li key={step.id} className={`flex-1 group ${index < steps.length - 1 ? 'flex items-center' : ''}`}>
              <div className="flex items-center w-full">
                <button
                  onClick={() => canNavigateToStep(step.id) && onNavigate(step.id)}
                  className={`flex flex-col items-center text-xs sm:text-sm font-medium text-center p-2 rounded-md w-full
                    ${canNavigateToStep(step.id) ? 'cursor-pointer hover:bg-gray-100' : 'cursor-not-allowed opacity-60'}`}
                  disabled={!canNavigateToStep(step.id)}
                  title={step.description}
                >
                  <div
                    className={`flex items-center justify-center w-8 h-8 sm:w-10 sm:h-10 rounded-full border-2 mb-1
                      ${currentStep === step.id ? 'border-blue-600 bg-blue-100 text-blue-700' :
                      (step.completed ? 'border-green-600 bg-green-100 text-green-700' :
                        'border-gray-400 bg-gray-50 text-gray-500 group-hover:border-gray-500')}`}
                  >
                    {!(step.completed && currentStep !== step.id) ? step.id : (
                      <svg className="w-4 h-4 sm:w-5 sm:h-5" fill="currentColor" viewBox="0 0 20 20">
                        <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd"></path>
                      </svg>
                    )}
                  </div>
                  <span className={`whitespace-nowrap ${currentStep === step.id ? 'text-blue-600 font-semibold' : (step.completed ? 'text-green-600' : 'text-gray-500 group-hover:text-gray-700')}`}>
                    {step.title}
                  </span>
                </button>
              </div>
              {index < steps.length - 1 && (
                <div className={`flex-auto border-t-2 transition-all duration-300 ease-in-out ${step.completed ? 'border-green-500' : 'border-gray-300'}`}></div>
              )}
            </li>
          ))}
        </ol>
      </div>
    </nav>
  );
};

export default HorizontalStepper;