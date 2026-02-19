use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{core::entidades::ItemHistorico, EstadoApp};

/// Lista os itens recentes para renderizacao inicial da interface.
#[tauri::command]
pub fn listar_historico(
  estado: State<'_, EstadoApp>,
  limite: Option<usize>,
) -> Result<Vec<ItemHistorico>, String> {
  let servico = estado
    .servico_historico
    .lock()
    .map_err(|_| "estado interno indisponivel".to_string())?;

  servico
    .listar_recentes(limite.unwrap_or(100))
    .map_err(|e| format!("falha ao listar historico: {e}"))
}

/// Executa busca textual com FTS5 para retorno rapido mesmo com base maior.
#[tauri::command]
pub fn buscar_historico(
  estado: State<'_, EstadoApp>,
  termo: &str,
) -> Result<Vec<ItemHistorico>, String> {
  let servico = estado
    .servico_historico
    .lock()
    .map_err(|_| "estado interno indisponivel".to_string())?;

  servico
    .buscar(termo)
    .map_err(|e| format!("falha ao buscar historico: {e}"))
}

/// Limpa o historico persistido por completo para cenarios de privacidade.
#[tauri::command]
pub fn limpar_historico(estado: State<'_, EstadoApp>) -> Result<(), String> {
  let servico = estado
    .servico_historico
    .lock()
    .map_err(|_| "estado interno indisponivel".to_string())?;

  servico
    .limpar()
    .map_err(|e| format!("falha ao limpar historico: {e}"))
}

/// Copia para o clipboard o item escolhido na lista para permitir
/// colagem imediata com Ctrl+V em qualquer aplicativo.
#[tauri::command]
pub fn copiar_item_para_clipboard(app: AppHandle, texto: &str) -> Result<(), String> {
  app
    .clipboard()
    .write_text(texto.to_string())
    .map_err(|e| format!("falha ao copiar item para clipboard: {e}"))
}
