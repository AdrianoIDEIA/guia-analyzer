// Troca automática: usa mock fora do Tauri
const isTauri = typeof window !== 'undefined' && '__TAURI__' in window;
export const { tauriService } = isTauri
  ? require('./tauri')
  : require('./tauri.mock');