import { create } from 'zustand';
import { GuiaRecord, KPIs, Filters } from '../types';

interface AppState {
  // Data
  rows: GuiaRecord[];
  kpis: KPIs | null;

  // UI State
  loading: boolean;
  error: string | null;

  // Filters
  filters: Filters;

  // Actions
  setRows: (rows: GuiaRecord[]) => void;
  setKpis: (kpis: KPIs) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;
  setFilters: (filters: Filters) => void;
  clearFilters: () => void;
}

export const useStore = create<AppState>((set) => ({
  // Initial state
  rows: [],
  kpis: null,
  loading: false,
  error: null,
  filters: {},

  // Actions
  setRows: (rows) => set({ rows }),
  setKpis: (kpis) => set({ kpis }),
  setLoading: (loading) => set({ loading }),
  setError: (error) => set({ error }),
  setFilters: (filters) => set({ filters }),
  clearFilters: () => set({ filters: {} }),
}));