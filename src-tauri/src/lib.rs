mod comandos;
mod core;
mod platform;
mod storage;

use std::sync::{Arc, Mutex};

use comandos::{
  buscar_historico,
  copiar_item_e_ocultar_janela,
  copiar_item_para_clipboard,
  limpar_historico,
  listar_historico,
};
use core::servico_historico::ServicoHistorico;
use platform::monitor_clipboard::iniciar_monitoramento_clipboard;
use storage::repositorio_sqlite::RepositorioSqlite;
use tauri::{AppHandle, Manager};
use std::time::Duration;
use std::thread;

#[derive(Clone)]
struct EstadoApp {
  servico_historico: Arc<Mutex<ServicoHistorico>>,
}

fn mostrar_janela_principal(app: &AppHandle) {
  if let Some(janela) = app.get_webview_window("principal") {
    // Fluxo defensivo para KDE/Wayland/X11:
    // 1) garante que nao esteja minimizada;
    // 2) torna visivel;
    // 3) sobe temporariamente para o topo;
    // 4) aplica foco.
    let _ = janela.unminimize();
    let _ = janela.show();
    let _ = janela.set_always_on_top(true);
    let _ = janela.set_focus();

    // Alguns compositores aplicam foco de forma assincrona; por isso
    // repetimos o foco apos curto atraso e então removemos o always-on-top.
    thread::sleep(Duration::from_millis(120));
    let _ = janela.unminimize();
    let _ = janela.show();
    let _ = janela.set_focus();
    let _ = janela.set_always_on_top(false);
  }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let repositorio = RepositorioSqlite::novo_padrao().expect("falha ao abrir repositorio sqlite");
  let servico_historico = ServicoHistorico::novo(repositorio, 1000);

  tauri::Builder::default()
    .plugin(tauri_plugin_clipboard_manager::init())
    .plugin(tauri_plugin_global_shortcut::Builder::new().build())
    .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
      mostrar_janela_principal(app);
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
      copiar_item_e_ocultar_janela,
      iniciar_monitoramento_clipboard
    ])
    .run(tauri::generate_context!())
    .expect("erro ao executar a aplicacao tauri");
}
