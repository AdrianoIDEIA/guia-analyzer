import { FileImporter } from './components/FileImporter';
import { useStore } from './state/useStore';
import './App.css';

function App() {
  const { loading, error, rows, kpis } = useStore();

  return (
    <div className="app">
      <header className="app-header">
        <h1>📊 Guia Analyzer</h1>
        <FileImporter />
      </header>
    
      <main className="app-main">
        {loading && <div className="loading">Carregando...</div>}
        {error && <div className="error">Erro: {error}</div>}
      
        {kpis && (
          <div className="kpis">
            <div className="kpi-card">
              <h3>Total Faturado</h3>
              <p>R$ {kpis.total_faturado.toFixed(2)}</p>
            </div>
            <div className="kpi-card">
              <h3>Total de Registros</h3>
              <p>{rows.length}</p>
            </div>
          </div>
        )}
      
        {rows.length > 0 && (
          <div className="data-preview">
            <h3>Primeiros 5 registros:</h3>
            <pre>{JSON.stringify(rows.slice(0, 5), null, 2)}</pre>
          </div>
        )}
      </main>
    </div>
  );
}

export default App;