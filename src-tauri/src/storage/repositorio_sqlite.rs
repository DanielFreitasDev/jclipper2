use std::{path::PathBuf, sync::{Arc, Mutex}};

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};

use crate::core::entidades::ItemHistorico;

#[derive(Clone)]
pub struct RepositorioSqlite {
  conexao: Arc<Mutex<Connection>>,
}

impl RepositorioSqlite {
  /// Cria um repositorio SQLite no diretorio de dados do usuario e aplica
  /// a migracao inicial com tabela principal e indice FTS5.
  pub fn novo_padrao() -> anyhow::Result<Self> {
    let caminho_banco = caminho_banco()?;
    let conexao = Connection::open(caminho_banco)?;
    let repositorio = Self {
      conexao: Arc::new(Mutex::new(conexao)),
    };
    repositorio.executar_migracoes()?;
    Ok(repositorio)
  }

  /// Insere item novo em transacao curta e atualiza o indice FTS5 para busca.
  pub fn inserir_item(&self, texto: &str) -> anyhow::Result<()> {
    let mut conexao = self.conexao.lock().map_err(|_| anyhow::anyhow!("mutex do sqlite indisponivel"))?;
    let transacao = conexao.transaction()?;

    transacao.execute(
      "INSERT INTO historico (texto, criado_em) VALUES (?1, datetime('now'))",
      params![texto],
    )?;

    let id = transacao.last_insert_rowid();
    transacao.execute(
      "INSERT INTO historico_fts (rowid, texto) VALUES (?1, ?2)",
      params![id, texto],
    )?;

    transacao.commit()?;
    Ok(())
  }

  /// Busca os itens recentes em ordem descrescente de criacao para renderizacao inicial.
  pub fn listar_recentes(&self, limite: i64) -> anyhow::Result<Vec<ItemHistorico>> {
    let conexao = self.conexao.lock().map_err(|_| anyhow::anyhow!("mutex do sqlite indisponivel"))?;
    let mut stmt = conexao.prepare(
      "SELECT id, texto, criado_em FROM historico ORDER BY id DESC LIMIT ?1"
    )?;

    let linhas = stmt.query_map(params![limite], mapear_item_historico)?;
    Ok(linhas.collect::<rusqlite::Result<Vec<_>>>()?)
  }

  /// Executa busca textual via FTS5 unindo o conteudo principal para devolver
  /// metadados completos utilizados pela interface.
  pub fn buscar_por_termo(&self, termo: &str) -> anyhow::Result<Vec<ItemHistorico>> {
    let conexao = self.conexao.lock().map_err(|_| anyhow::anyhow!("mutex do sqlite indisponivel"))?;
    let mut stmt = conexao.prepare(
      "SELECT h.id, h.texto, h.criado_em
       FROM historico_fts f
       JOIN historico h ON h.id = f.rowid
       WHERE historico_fts MATCH ?1
       ORDER BY h.id DESC
       LIMIT 120"
    )?;

    let linhas = stmt.query_map(params![termo], mapear_item_historico)?;
    Ok(linhas.collect::<rusqlite::Result<Vec<_>>>()?)
  }

  /// Aplica retencao por quantidade para manter custo de busca e tamanho
  /// de banco sob controle.
  pub fn aplicar_politica_retencao(&self, limite: i64) -> anyhow::Result<()> {
    let conexao = self.conexao.lock().map_err(|_| anyhow::anyhow!("mutex do sqlite indisponivel"))?;
    conexao.execute(
      "DELETE FROM historico
       WHERE id NOT IN (
         SELECT id FROM historico ORDER BY id DESC LIMIT ?1
       )",
      params![limite],
    )?;

    conexao.execute(
      "DELETE FROM historico_fts
       WHERE rowid NOT IN (
         SELECT id FROM historico
       )",
      [],
    )?;

    Ok(())
  }

  /// Remove todo o historico e o indice para modo de limpeza total.
  pub fn limpar(&self) -> anyhow::Result<()> {
    let conexao = self.conexao.lock().map_err(|_| anyhow::anyhow!("mutex do sqlite indisponivel"))?;
    conexao.execute("DELETE FROM historico", [])?;
    conexao.execute("DELETE FROM historico_fts", [])?;
    Ok(())
  }

  fn executar_migracoes(&self) -> anyhow::Result<()> {
    let conexao = self.conexao.lock().map_err(|_| anyhow::anyhow!("mutex do sqlite indisponivel"))?;
    conexao.execute_batch(
      "PRAGMA journal_mode=WAL;
       PRAGMA synchronous=NORMAL;

       CREATE TABLE IF NOT EXISTS historico (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         texto TEXT NOT NULL,
         criado_em TEXT NOT NULL
       );

       CREATE VIRTUAL TABLE IF NOT EXISTS historico_fts
       USING fts5(texto, content='historico', content_rowid='id');"
    )?;

    Ok(())
  }
}

fn caminho_banco() -> anyhow::Result<PathBuf> {
  let base = dirs::data_local_dir().ok_or_else(|| anyhow::anyhow!("diretorio local do usuario indisponivel"))?;
  let diretorio = base.join("jclipper");
  std::fs::create_dir_all(&diretorio)?;
  Ok(diretorio.join("history.sqlite3"))
}

fn mapear_item_historico(row: &rusqlite::Row<'_>) -> rusqlite::Result<ItemHistorico> {
  let criado_em_texto: String = row.get(2)?;
  let criado_em = DateTime::parse_from_rfc3339(&format!("{}Z", criado_em_texto.replace(' ', "T")))
    .map(|d| d.with_timezone(&Utc))
    .unwrap_or_else(|_| Utc::now());

  Ok(ItemHistorico {
    id: row.get(0)?,
    texto: row.get(1)?,
    criado_em,
  })
}
