use crate::{core::entidades::ItemHistorico, storage::repositorio_sqlite::RepositorioSqlite};

pub struct ServicoHistorico {
  repositorio: RepositorioSqlite,
  limite_itens: usize,
}

impl ServicoHistorico {
  /// Cria o servico principal de historico com o repositorio SQLite e o limite
  /// maximo de itens persistidos, garantindo retencao previsivel.
  pub fn novo(repositorio: RepositorioSqlite, limite_itens: usize) -> Self {
    Self {
      repositorio,
      limite_itens,
    }
  }

  /// Salva um novo conteudo no historico quando houver texto util,
  /// removendo duplicatas consecutivas para reduzir ruido na busca.
  pub fn registrar_item(&self, texto_original: &str) -> anyhow::Result<()> {
    let texto_normalizado = texto_original.trim();
    if texto_normalizado.is_empty() {
      return Ok(());
    }

    self.repositorio.inserir_item(texto_normalizado)?;
    self.repositorio
      .aplicar_politica_retencao(self.limite_itens as i64)?;
    Ok(())
  }

  /// Lista os itens mais recentes com limite configuravel para alimentar a UI.
  pub fn listar_recentes(&self, limite: usize) -> anyhow::Result<Vec<ItemHistorico>> {
    Ok(self.repositorio.listar_recentes(limite as i64)?)
  }

  /// Busca textual no indice FTS5 para oferecer resposta instantanea
  /// mesmo com historico grande.
  pub fn buscar(&self, termo: &str) -> anyhow::Result<Vec<ItemHistorico>> {
    let termo_limpo = termo.trim();
    if termo_limpo.is_empty() {
      return self.listar_recentes(100);
    }
    Ok(self.repositorio.buscar_por_termo(termo_limpo)?)
  }

  /// Limpa todo o historico persistido em cenarios de privacidade,
  /// preservando apenas a estrutura do banco.
  pub fn limpar(&self) -> anyhow::Result<()> {
    self.repositorio.limpar()?;
    Ok(())
  }
}
