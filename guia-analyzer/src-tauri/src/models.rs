use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuiaRecord {
    pub data: Option<String>,
    pub nro_guia: Option<i32>,
    pub tipo: Option<String>,
    pub paciente: Option<String>,
    pub carteirinha: Option<String>,
    pub prestador: Option<String>,
    pub medico_executante: Option<String>,
    pub repasse_para: Option<String>,
    pub operadora: Option<String>,
    pub valor: Option<f64>,
    pub cid10: Option<String>,
    pub senha: Option<String>,
    pub medico_solicitante: Option<String>,
    pub bloquear_faturamento: Option<String>,
    pub remessa: Option<i32>,
    pub protocolo: Option<String>,
    pub data_protocolo: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KPIs {
    pub total_faturado: f64,
    pub total_por_operadora: std::collections::HashMap<String, f64>,
    pub total_por_tipo: std::collections::HashMap<String, f64>,
    pub contagem_por_medico: std::collections::HashMap<String, i32>,
    pub guias_por_mes: std::collections::HashMap<String, i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Filters {
    pub mes: Option<String>,
    pub operadora: Option<String>,
    pub tipo: Option<String>,
    pub medico: Option<String>,
}