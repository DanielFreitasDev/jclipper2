mod comandos;
mod core;
mod platform;
mod storage;

use std::sync::{Arc, Mutex};

use comandos::{
  buscar_historico,
  copiar_item_para_clipboard,
  limpar_historico,
  listar_historico,
};
use core::servico_historico::ServicoHistorico;
use platform::monitor_clipboard::iniciar_monitoramento_clipboard;
use storage::repositorio_sqlite::RepositorioSqlite;
use tauri::Manager;

#[derive(Clone)]
struct EstadoApp {
  servico_historico: Arc<Mutex<ServicoHistorico>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let repositorio = RepositorioSqlite::novo_padrao().expect("falha ao abrir repositorio sqlite");
  let servico_historico = ServicoHistorico::novo(repositorio, 1000);

  tauri::Builder::default()
    .plugin(tauri_plugin_clipboard_manager::init())
    .plugin(tauri_plugin_global_shortcut::Builder::new().build())
    .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
      if let Some(janela) = app.get_webview_window("principal") {
        let _ = janela.show();
        let _ = janela.set_focus();
      }
    }))
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      app.manage(EstadoApp {
        servico_historico: Arc::new(Mutex::new(servico_historico)),
      });

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      listar_historico,
      buscar_historico,
      limpar_historico,
      copiar_item_para_clipboard,
      iniciar_monitoramento_clipboard
    ])
    .run(tauri::generate_context!())
    .expect("erro ao executar a aplicacao tauri");
}
