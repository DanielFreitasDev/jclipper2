import { invoke } from '@tauri-apps/api/core';
import type { ItemHistorico } from './types';

export async function buscarHistorico(termo: string): Promise<ItemHistorico[]> {
  return invoke<ItemHistorico[]>('buscar_historico', { termo });
}

export async function listarHistorico(limite = 100): Promise<ItemHistorico[]> {
  return invoke<ItemHistorico[]>('listar_historico', { limite });
}

export async function limparHistorico(): Promise<void> {
  return invoke<void>('limpar_historico');
}

export async function iniciarMonitoramentoClipboard(): Promise<void> {
  return invoke<void>('iniciar_monitoramento_clipboard');
}

export async function copiarItemParaClipboard(texto: string): Promise<void> {
  return invoke<void>('copiar_item_para_clipboard', { texto });
}

export async function copiarItemEOcultarJanela(texto: string): Promise<void> {
  return invoke<void>('copiar_item_e_ocultar_janela', { texto });
}
