# jclipper (Rust + Tauri 2 + SvelteKit)

Rebuild Linux-first do JClipper com foco em performance, UX moderna e evolucao sustentavel.

## Stack

- Rust (core da aplicacao)
- Tauri 2 (shell desktop)
- SvelteKit + TypeScript (UI)
- SQLite + FTS5 (persistencia e busca)

## Arquitetura

- `src-tauri/src/core`: regras de historico, deduplicacao e retencao.
- `src-tauri/src/platform`: integracoes de clipboard/shortcut por plataforma.
- `src-tauri/src/storage`: persistencia SQLite, migracoes e busca FTS5.
- `src-tauri/src/comandos.rs`: contratos IPC internos do Tauri.
- `src/routes`: popup/UI com busca instantanea.

## Comandos

- `pnpm install`
- `pnpm tauri:dev`
- `pnpm tauri:build`
- `pnpm check`

## Linux e Wayland

Global shortcuts no Wayland variam por compositor/portal. O projeto ja esta preparado para fallback via comando CLI (`--toggle`) na fase seguinte.

## Fases recomendadas

1. MVP Linux: historico + popup + busca + tray + atalho.
2. Paridade com versao Java: filtros, UX e limpeza.
3. Distribuicao: `.deb`, `.rpm`, `AppImage`.
4. Extensao cross-platform: Windows e macOS.
5. IA local opcional: embeddings e classificacao com Ollama.
