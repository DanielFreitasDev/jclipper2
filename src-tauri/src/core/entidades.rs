use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ItemHistorico {
  pub id: i64,
  pub texto: String,
  pub criado_em: DateTime<Utc>,
}
