import { createContext, useContext } from 'react';
import type { LevelProgressState } from '../types';

export interface ActiveLevelContextValue {
  activeLevel: string;
  setActiveLevel: (lvl: string) => void;
  progression: LevelProgressState[];
  devMode: boolean;
}

export const ActiveLevelContext = createContext<ActiveLevelContextValue>({
  activeLevel: '1',
  setActiveLevel: () => {},
  progression: [],
  devMode: false,
});

export function useActiveLevel(): ActiveLevelContextValue {
  return useContext(ActiveLevelContext);
}
