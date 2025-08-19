export interface GuiaRecord {
  data?: string;
  nro_guia?: number;
  tipo?: string;
  paciente?: string;
  carteirinha?: string;
  prestador?: string;
  medico_executante?: string;
  repasse_para?: string;
  operadora?: string;
  valor?: number;
  cid10?: string;
  senha?: string;
  medico_solicitante?: string;
  bloquear_faturamento?: string;
  remessa?: number;
  protocolo?: string;
  data_protocolo?: string;
}

export interface KPIs {
  total_faturado: number;
  total_por_operadora: Record<string, number>;
  total_por_tipo: Record<string, number>;
  contagem_por_medico: Record<string, number>;
  guias_por_mes: Record<string, number>;
}

export interface Filters {
  mes?: string;
  operadora?: string;
  tipo?: string;
  medico?: string;
}