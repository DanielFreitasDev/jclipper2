# jclipper (Rust + Tauri 2 + SvelteKit)

Rebuild Linux-first do JClipper com foco em performance, UX moderna e evolucao sustentavel.

## Visao geral

O `jclipper` e um gerenciador de historico da area de transferencia com:

- captura continua de novos itens de clipboard;
- busca textual instantanea com SQLite FTS5;
- selecao por clique para copiar de volta ao clipboard;
- fluxo pensado para abrir por atalho global no Linux.

## Stack

- Rust (core da aplicacao)
- Tauri 2 (shell desktop)
- SvelteKit + TypeScript (UI)
- SQLite + FTS5 (persistencia e busca)

## Arquitetura

- `src-tauri/src/core`: regras de historico, deduplicacao e retencao.
- `src-tauri/src/platform`: integracoes de clipboard/shortcut por plataforma.
- `src-tauri/src/storage`: persistencia SQLite, migracoes e busca FTS5.
- `src-tauri/src/comandos.rs`: comandos internos IPC (Tauri).
- `src/routes`: interface principal e interacoes de usuario.

## Pre-requisitos

- Ubuntu 24.04+ ou Kubuntu 24.04+ (recomendado)
- Rust toolchain (cargo/rustc)
- Node.js 20+ (recomendado 22+)
- pnpm 10+

## Instalacao de dependencias no Ubuntu/Kubuntu (APT)

Execute uma vez:

```bash
sudo apt update
sudo apt install -y \
  build-essential curl wget file \
  libgtk-3-dev libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf
```

Observacoes:

- `libwebkit2gtk-4.1-dev` e necessario para o runtime webview do Tauri.
- `libayatana-appindicator3-dev` prepara o caminho para integracao com tray.

## Instalacao de Rust/Node/pnpm

### Rust

```bash
curl https://sh.rustup.rs -sSf | sh -s -- -y
source "$HOME/.cargo/env"
```

### Node e pnpm

Se voce ja possui Node instalado, ative o pnpm via corepack:

```bash
corepack enable
corepack prepare pnpm@latest --activate
```

## Como compilar

Na raiz do projeto:

```bash
cd /home/daniel/desenvolvimento/temporarios/jclipper
pnpm install
pnpm check
pnpm tauri:build
```

Artefato principal gerado:

- binario release: `src-tauri/target/release/jclipper`

## Como executar

### Modo desenvolvimento

```bash
pnpm tauri:dev
```

### Modo release

```bash
/home/daniel/desenvolvimento/temporarios/jclipper/src-tauri/target/release/jclipper
```

## Atalho global no Kubuntu (KDE Plasma)

### 1) Criar comando global

1. Abra **Configuracoes do Sistema**.
2. Va em **Atalhos**.
3. Clique em **Adicionar novo** -> **Comando ou Script**.
4. Nome sugerido: `jclipper`.
5. Comando:

```bash
/home/daniel/desenvolvimento/temporarios/jclipper/src-tauri/target/release/jclipper
```

### 2) Definir tecla de atalho

1. Na mesma tela, clique em **Adicionar atalho**.
2. Pressione a combinacao desejada (ex.: `Meta+V`).
3. Aplique/salve as alteracoes.

### 3) Fluxo de uso

1. Copie qualquer texto normalmente (`Ctrl+C`).
2. Pressione seu atalho global (ex.: `Meta+V`) para abrir o `jclipper`.
3. Clique no item desejado da lista.
4. A janela fecha automaticamente.
5. Volte ao aplicativo alvo e cole com `Ctrl+V`.

## Atalho global no Ubuntu GNOME (resumo)

Se estiver no Ubuntu GNOME:

1. **Configuracoes** -> **Teclado** -> **Atalhos de teclado**.
2. Crie um atalho customizado com o mesmo comando do binario release.
3. Defina a combinacao de teclas.

## Wayland e comportamento de atalho

No Linux/Wayland, suporte de atalhos globais depende de compositor/portal.
No KDE geralmente funciona bem com atalho de comando do sistema (como descrito acima), que e o caminho recomendado para confiabilidade.

## Comandos uteis

- instalar deps JS: `pnpm install`
- checagem Svelte/TS: `pnpm check`
- desenvolvimento desktop: `pnpm tauri:dev`
- build release: `pnpm tauri:build`
- checagem Rust: `cd src-tauri && cargo check`

## Solucao de problemas rapida

- erro de dependencia WebKitGTK: confirme `libwebkit2gtk-4.1-dev` instalado.
- atalho nao abre janela: valide o caminho absoluto do binario no atalho do KDE.
- lista nao atualiza: reabra o app e confirme permissao de clipboard no ambiente.
- nao copia ao clicar: teste no binario mais recente (recompile com `pnpm tauri:build`).

## Roadmap resumido

1. MVP Linux: historico + popup + busca + tray + atalho.
2. Paridade com versao Java: filtros, UX e limpeza.
3. Distribuicao: `.deb`, `.rpm`, `AppImage`.
4. Extensao cross-platform: Windows e macOS.
5. IA local opcional: embeddings e classificacao com Ollama.
