import type { GuiaRecord, KPIs, Filters } from '../types/index';

const demoRows: GuiaRecord[] = [];
const demoKpis: KPIs = { total_faturado: 0 };

export const tauriService = {
  async selectAndLoadFile() { /* no-op */ },
  async getRows(_filters: Filters): Promise<GuiaRecord[]> { return demoRows; },
  async getKpis(_filters: Filters): Promise<KPIs> { return demoKpis; },
};