// src/services/tauri.ts
import { invoke } from '@tauri-apps/api/tauri';
import { open } from '@tauri-apps/api/dialog';
import type { GuiaRecord, KPIs, Filters } from '../types/index';

export const tauriService = {
  async selectAndLoadFile(): Promise<void> {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Planilhas', extensions: ['xlsx', 'xls'] }],
    });
    if (!selected || Array.isArray(selected)) return;
    await invoke('load_spreadsheet', { path: selected });
  },

  async getRows(filters: Filters): Promise<GuiaRecord[]> {
    const rows = await invoke<GuiaRecord[]>('get_rows', { filters });
    return rows ?? [];
  },

  async getKpis(filters: Filters): Promise<KPIs> {
    const kpis = await invoke<KPIs>('get_kpis', { filters });
    return kpis;
  },
};