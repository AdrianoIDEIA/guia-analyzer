import React from 'react';
import { useStore } from '../state/useStore';
import { tauriService } from '../services/tauri';

export const FileImporter: React.FC = () => {
  const { setLoading, setError, setRows, setKpis, filters } = useStore();

  const handleImport = async () => {
    try {
      setLoading(true);
      setError(null);
    
      await tauriService.selectAndLoadFile();
    
      // Carregar dados iniciais
      const [rows, kpis] = await Promise.all([
        tauriService.getRows(filters),
        tauriService.getKpis(filters)
      ]);
    
      setRows(rows);
      setKpis(kpis);
    } catch (error) {
      setError(error instanceof Error ? error.message : 'Erro desconhecido');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="file-importer">
      <button 
        onClick={handleImport}
        className="import-btn"
      >
        📁 Importar Planilha
      </button>
    </div>
  );
};