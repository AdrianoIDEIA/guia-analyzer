use crate::models::{GuiaRecord, KPIs, Filters};
use calamine::{Reader, Xlsx, open_workbook};
use std::collections::HashMap;
use tauri::State;
use std::sync::Mutex;

pub type AppState = Mutex<Vec<GuiaRecord>>;

#[tauri::command]
pub async fn load_file(
    file_path: String,
    state: State<'_, AppState>
) -> Result<String, String> {
    let mut workbook: Xlsx<_> = open_workbook(&file_path)
        .map_err(|e| format!("Erro ao abrir arquivo: {}", e))?;
  
    let worksheet = workbook.worksheet_range_at(0)
        .ok_or("Planilha não encontrada")?
        .map_err(|e| format!("Erro ao ler planilha: {}", e))?;
  
    let mut records = Vec::new();
    let mut rows = worksheet.rows();
  
    // Pular cabeçalho
    rows.next();
  
    for row in rows {
        let record = GuiaRecord {
            data: parse_date_cell(&row[0]),
            nro_guia: parse_int_cell(&row[1]),
            tipo: parse_string_cell(&row[2]),
            paciente: parse_string_cell(&row[3]),
            carteirinha: parse_string_cell(&row[4]),
            prestador: parse_string_cell(&row[5]),
            medico_executante: parse_string_cell(&row[6]),
            repasse_para: parse_string_cell(&row[7]),
            operadora: parse_string_cell(&row[8]),
            valor: parse_value_cell(&row[9]),
            cid10: parse_string_cell(&row[10]),
            senha: parse_string_cell(&row[11]),
            medico_solicitante: parse_string_cell(&row[12]),
            bloquear_faturamento: parse_string_cell(&row[13]),
            remessa: parse_int_cell(&row[14]),
            protocolo: parse_string_cell(&row[15]),
            data_protocolo: parse_string_cell(&row[16]),
        };
        records.push(record);
    }
  
    let mut data = state.lock().unwrap();
    *data = records;
  
    Ok(format!("Carregados {} registros", data.len()))
}

#[tauri::command]
pub async fn get_rows(
    filters: Filters,
    state: State<'_, AppState>
) -> Result<Vec<GuiaRecord>, String> {
    let data = state.lock().unwrap();
    let filtered: Vec<GuiaRecord> = data.iter()
        .filter(|record| apply_filters(record, &filters))
        .cloned()
        .collect();
  
    Ok(filtered)
}

#[tauri::command]
pub async fn get_kpis(
    filters: Filters,
    state: State<'_, AppState>
) -> Result<KPIs, String> {
    let data = state.lock().unwrap();
    let filtered: Vec<&GuiaRecord> = data.iter()
        .filter(|record| apply_filters(record, &filters))
        .collect();
  
    let mut total_faturado = 0.0;
    let mut total_por_operadora = HashMap::new();
    let mut total_por_tipo = HashMap::new();
    let mut contagem_por_medico = HashMap::new();
    let mut guias_por_mes = HashMap::new();
  
    for record in filtered {
        // Total faturado
        if let Some(valor) = record.valor {
            total_faturado += valor;
        }
      
        // Total por operadora
        if let (Some(operadora), Some(valor)) = (&record.operadora, record.valor) {
            *total_por_operadora.entry(operadora.clone()).or_insert(0.0) += valor;
        }
      
        // Total por tipo
        if let (Some(tipo), Some(valor)) = (&record.tipo, record.valor) {
            *total_por_tipo.entry(tipo.clone()).or_insert(0.0) += valor;
        }
      
        // Contagem por médico
        if let Some(medico) = &record.medico_executante {
            *contagem_por_medico.entry(medico.clone()).or_insert(0) += 1;
        }
      
        // Guias por mês
        if let Some(data) = &record.data {
            if let Some(mes) = extract_month_year(data) {
                *guias_por_mes.entry(mes).or_insert(0) += 1;
            }
        }
    }
  
    Ok(KPIs {
        total_faturado,
        total_por_operadora,
        total_por_tipo,
        contagem_por_medico,
        guias_por_mes,
    })
}

// Funções auxiliares
fn parse_date_cell(cell: &calamine::DataType) -> Option<String> {
    match cell {
        calamine::DataType::String(s) => {
            if s.trim().is_empty() || s.trim().to_lowercase() == "nan" {
                None
            } else {
                parse_date_to_iso(s.trim())
            }
        }
        _ => None,
    }
}

fn parse_date_to_iso(date_str: &str) -> Option<String> {
    // Converter dd/mm/aaaa para aaaa-mm-dd
    let parts: Vec<&str> = date_str.split('/').collect();
    if parts.len() == 3 {
        Some(format!("{}-{:0>2}-{:0>2}", parts[2], parts[1], parts[0]))
    } else {
        None
    }
}

fn parse_value_cell(cell: &calamine::DataType) -> Option<f64> {
    match cell {
        calamine::DataType::String(s) => {
            if s.trim().is_empty() || s.trim().to_lowercase() == "nan" {
                None
            } else {
                // Substituir vírgula por ponto
                let normalized = s.replace(',', '.');
                normalized.parse().ok()
            }
        }
        calamine::DataType::Float(f) => Some(*f),
        calamine::DataType::Int(i) => Some(*i as f64),
        _ => None,
    }
}

fn parse_string_cell(cell: &calamine::DataType) -> Option<String> {
    match cell {
        calamine::DataType::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || trimmed.to_lowercase() == "nan" {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        _ => None,
    }
}

fn parse_int_cell(cell: &calamine::DataType) -> Option<i32> {
    match cell {
        calamine::DataType::Int(i) => Some(*i as i32),
        calamine::DataType::Float(f) => Some(*f as i32),
        calamine::DataType::String(s) => {
            if s.trim().is_empty() || s.trim().to_lowercase() == "nan" {
                None
            } else {
                s.trim().parse().ok()
            }
        }
        _ => None,
    }
}

fn apply_filters(record: &GuiaRecord, filters: &Filters) -> bool {
    if let Some(mes_filter) = &filters.mes {
        if let Some(data) = &record.data {
            if let Some(mes_record) = extract_month_year(data) {
                if mes_record != *mes_filter {
                    return false;
                }
            } else {
                return false;
            }
        } else {
            return false;
        }
    }
  
    if let Some(operadora_filter) = &filters.operadora {
        if let Some(operadora) = &record.operadora {
            if !operadora.contains(operadora_filter) {
                return false;
            }
        } else {
            return false;
        }
    }
  
    if let Some(tipo_filter) = &filters.tipo {
        if let Some(tipo) = &record.tipo {
            if *tipo != *tipo_filter {
                return false;
            }
        } else {
            return false;
        }
    }
  
    if let Some(medico_filter) = &filters.medico {
        if let Some(medico) = &record.medico_executante {
            if !medico.contains(medico_filter) {
                return false;
            }
        } else {
            return false;
        }
    }
  
    true
}

fn extract_month_year(date_iso: &str) -> Option<String> {
    // De aaaa-mm-dd extrair aaaa-mm
    if date_iso.len() >= 7 {
        Some(date_iso[..7].to_string())
    } else {
        None
    }
}