<script lang="ts">
  import { onMount } from 'svelte';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import {
    buscarHistorico,
    copiarItemEOcultarJanela,
    iniciarMonitoramentoClipboard,
    limparHistorico,
    listarHistorico
  } from '$lib/api';
  import type { ItemHistorico } from '$lib/types';

  let termoBusca = '';
  let itens: ItemHistorico[] = [];
  let carregando = false;
  let erro = '';
  let aviso = '';
  let inputBusca: HTMLInputElement | undefined;

  function focarCampoBusca() {
    requestAnimationFrame(() => {
      inputBusca?.focus();
      inputBusca?.select();
    });
  }

  async function carregarHistorico() {
    carregando = true;
    erro = '';

    try {
      itens = termoBusca.trim() ? await buscarHistorico(termoBusca) : await listarHistorico(120);
    } catch (e) {
      erro = e instanceof Error ? e.message : 'Falha ao carregar historico';
    } finally {
      carregando = false;
    }
  }

  async function acaoLimparHistorico() {
    if (!confirm('Deseja limpar todo o historico?')) {
      return;
    }

    try {
      await limparHistorico();
      await carregarHistorico();
    } catch (e) {
      erro = e instanceof Error ? e.message : 'Falha ao limpar historico';
    }
  }

  async function selecionarItem(item: ItemHistorico) {
    erro = '';

    try {
      await copiarItemEOcultarJanela(item.texto);
    } catch (e) {
      erro = e instanceof Error ? e.message : 'Falha ao copiar item e ocultar janela';
    }
  }

  onMount(() => {
    let removerListenerClipboard: UnlistenFn | null = null;

    const atualizarAoFocar = () => {
      void carregarHistorico();
      focarCampoBusca();
    };

    const atualizarAoFicarVisivel = () => {
      if (document.visibilityState === 'visible') {
        void carregarHistorico();
        focarCampoBusca();
      }
    };

    async function inicializar() {
      try {
        await iniciarMonitoramentoClipboard();
        await carregarHistorico();
        focarCampoBusca();

        removerListenerClipboard = await listen('clipboard-atualizado', () => {
          void carregarHistorico();
        });

        window.addEventListener('focus', atualizarAoFocar);
        document.addEventListener('visibilitychange', atualizarAoFicarVisivel);
      } catch (e) {
        erro = e instanceof Error ? e.message : 'Falha ao iniciar o aplicativo';
      }
    }

    void inicializar();

    return () => {
      if (removerListenerClipboard) {
        void removerListenerClipboard();
      }
      window.removeEventListener('focus', atualizarAoFocar);
      document.removeEventListener('visibilitychange', atualizarAoFicarVisivel);
    };
  });
</script>

<svelte:head>
  <title>jclipper</title>
</svelte:head>

<main class="pagina">
  <header class="cabecalho">
    <h1>jclipper</h1>
    <p>Gerenciador de clipboard com busca instantanea e persistencia local</p>
  </header>

  <section class="filtros">
    <input
      bind:this={inputBusca}
      bind:value={termoBusca}
      on:input={carregarHistorico}
      placeholder="Buscar no historico..."
      aria-label="Buscar no historico"
    />

    <button on:click={acaoLimparHistorico}>Limpar historico</button>
  </section>

  {#if erro}
    <p class="erro">{erro}</p>
  {/if}

  {#if aviso}
    <p class="aviso">{aviso}</p>
  {/if}

  {#if carregando}
    <p class="status">Carregando...</p>
  {:else if itens.length === 0}
    <p class="status">Nenhum item no historico</p>
  {:else}
    <ul class="lista">
      {#each itens as item}
        <li>
          <article>
            <button class="item-botao" on:click={() => selecionarItem(item)} title="Copiar este item">
              <p>{item.texto}</p>
              <small>{new Date(item.criado_em).toLocaleString()}</small>
            </button>
          </article>
        </li>
      {/each}
    </ul>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    background: radial-gradient(circle at top left, #17202f, #090d16 65%);
    color: #e8edf7;
  }

  .pagina {
    max-width: 900px;
    margin: 0 auto;
    padding: 24px 16px 40px;
  }

  .cabecalho h1 {
    margin: 0;
    font-size: 2rem;
    letter-spacing: 0.06rem;
  }

  .cabecalho p {
    margin-top: 8px;
    color: #a6b6d4;
  }

  .filtros {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 10px;
    margin: 20px 0;
  }

  input,
  button {
    border: 1px solid #3f5278;
    border-radius: 10px;
    padding: 10px 12px;
    font: inherit;
  }

  input {
    background: #0f1728;
    color: #e8edf7;
  }

  .filtros > button {
    background: #223559;
    color: #f3f7ff;
    cursor: pointer;
  }

  .lista {
    display: grid;
    gap: 10px;
    list-style: none;
    padding: 0;
    margin: 0;
  }

  article {
    border: 1px solid #32486f;
    border-radius: 12px;
    background: #121c31;
    padding: 0;
  }

  .item-botao {
    width: 100%;
    text-align: left;
    background: transparent;
    border: none;
    color: inherit;
    padding: 12px;
    cursor: pointer;
    border-radius: 12px;
  }

  .item-botao:hover {
    background: #1b2a46;
  }

  .item-botao p {
    margin: 0 0 8px;
    white-space: pre-wrap;
    word-break: break-word;
  }

  .item-botao small {
    color: #93a5c9;
  }

  .status,
  .erro,
  .aviso {
    padding: 10px;
    border-radius: 8px;
  }

  .erro {
    background: #5b1d2c;
    color: #ffd9e0;
  }

  .aviso {
    background: #1f3d2a;
    color: #d8ffe8;
  }

  @media (max-width: 640px) {
    .filtros {
      grid-template-columns: 1fr;
    }
  }
</style>
