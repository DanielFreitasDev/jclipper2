use std::{sync::Mutex, thread, time::Duration};

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::EstadoApp;

static MONITOR_ATIVO: Mutex<bool> = Mutex::new(false);

/// Inicia monitoramento simples por polling para Linux-first MVP.
/// O desenho privilegia robustez inicial e permite evolucao futura
/// para integracoes nativas por portal/compositor no Wayland.
#[tauri::command]
pub fn iniciar_monitoramento_clipboard(
  app: AppHandle,
  estado: State<'_, EstadoApp>,
) -> Result<(), String> {
  let mut monitor_ativo = MONITOR_ATIVO
    .lock()
    .map_err(|_| "estado do monitor indisponivel".to_string())?;

  if *monitor_ativo {
    return Ok(());
  }
  *monitor_ativo = true;
  drop(monitor_ativo);

  let servico = estado.servico_historico.clone();
  thread::spawn(move || {
    let mut ultimo_texto = String::new();

    loop {
      if let Some(texto) = ler_clipboard_atual(&app) {
        if !texto.is_empty() && texto != ultimo_texto {
          if let Ok(servico_lock) = servico.lock() {
            let _ = servico_lock.registrar_item(&texto);
          }
          let _ = app.emit("clipboard-atualizado", ());
          ultimo_texto = texto;
        }
      }
      thread::sleep(Duration::from_millis(300));
    }
  });

  Ok(())
}

fn ler_clipboard_atual(app: &AppHandle) -> Option<String> {
  app
    .clipboard()
    .read_text()
    .ok()
    .map(|texto| texto.trim().to_string())
}
