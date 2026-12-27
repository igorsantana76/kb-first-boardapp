# Spec NNN — Título curto da fatia

| Campo | Valor |
|-------|-------|
| **Spec** | `NNN-nome-curto` |
| **Status** | Rascunho / Em revisão / Aprovada / Implementada / Substituída |
| **Data** | AAAA-MM-DD |
| **Autor(es)** | |
| **Relacionados** | ADRs, specs anteriores, issues |

> Preencha esta spec **antes** de escrever código de feature (SDD). Mantenha o
> status atualizado e marque os critérios de aceite somente quando houver teste
> ou verificação manual correspondente.

## 1. Contexto

Por que esta fatia existe? Qual problema do usuário ela resolve? O que já
existe hoje no KeyBoard (rotas, tabelas, atalhos) que será afetado?

## 2. Objetivos

- [ ] Objetivo mensurável 1
- [ ] Objetivo mensurável 2

## 3. Não-objetivos

Deixe explícito o que fica **fora** desta fatia para evitar crescimento de
escopo.

- Não inclui …
- Fica para a spec `NNN+1-…`

## 4. Modelo de dados

### Mudanças de schema

Nova migração: `backend/migrations/NNNN_descricao.sql` (nunca editar migrações
aplicadas). Descreva tabelas, colunas, tipos, restrições, índices e chaves
estrangeiras (`ON DELETE CASCADE`?). O que acontece com dados existentes?

```sql
-- DDL resumido ou link para a migração
```

### Regras de domínio

- IDs, timestamps, ordenação (`position`), validação de campos, limites.
- Se houver ordenação, defina como posições são calculadas (append, prepend,
  midpoint) e como o frontend espelha o cálculo.
- Glossário: termos novos ou alterados em `docs/ubiquitous-language.md`.

## 5. Contrato da API

Para cada rota nova ou alterada: método, caminho, corpo, resposta de sucesso,
erros e códigos. Lembre-se de atualizar as anotações `#[utoipa::path]` e os
schemas (`ToSchema`); `/openapi.json` e `/scalar` devem refletir tudo.

| Método | Rota | Sucesso | Erros | Descrição |
|--------|------|---------|-------|-----------|
| `GET` | `/api/...` | `200` | `404`, `500` | … |

Exemplo de corpo de requisição e resposta (JSON).

Todos os erros usam `{ "error": { "code", "message" } }` com `code` em
`bad_request` (400), `not_found` (404), `conflict` (409) ou `internal_error`
(500). Payloads inválidos, tipos errados e enums desconhecidos retornam **400**.

## 6. UX de teclado, mouse e toque

### Teclado

| Tecla | Contexto | Ação |
|-------|----------|------|
| | | |

- Onde o foco inicial cai ao abrir a tela/board?
- O que acontece com o foco ao abrir/fechar camadas (modais, paleta, inline)?
- Atalhos são ignorados em campos editáveis? `Esc` sempre fecha a camada do
  topo? Ações mutáveis ignoram repetição de tecla?
- Alterações em `src/lib/keyboard/shortcuts.ts` e nos testes de unidade.

### Mouse

- Cliques, botões, menus, arrastar e soltar (metades de cima/baixo, fundo da
  coluna), confirmações.

### Toque / mobile

- Viewport alvo (ex.: 390×844), alvos mínimos de 44px, scroll horizontal +
  snap, seletores explícitos para ações que dependem de arrastar.
- O que o teste E2E mobile precisa provar?

## 7. Casos de borda

- Listas vazias (board sem colunas, coluna sem cards, nenhum board).
- Limites (primeira/última coluna, primeiro/último card, clamps de linha).
- Strings vazias/só espaços, textos longos, caracteres especiais/acentos.
- Falhas de API e rollback de atualizações otimistas.
- Concorrência (códigos únicos, locks de escrita).
- Exaustão de precisão de posições.

## 8. Critérios de aceite

- [ ] Rota X responde … e está documentada em `/openapi.json` (coberta por
      teste de integração `nome_do_teste`).
- [ ] Atalho Y faz … (coberto por teste Vitest `…` e E2E `…`).
- [ ] Estado inválido Z é rejeitado com status/código …
- [ ] UI em português, acessível (foco visível, ARIA, 44px no toque).
- [ ] `make lint`, `make test` e `make test-e2e` verdes.
- [ ] README, glossário e docs atualizados.

## 9. Plano de testes

| Camada | Arquivo | Casos |
|--------|---------|-------|
| Unitário Rust | `backend/src/...` | |
| Integração Rust | `backend/tests/api_integration.rs` | |
| Unitário frontend | `frontend/src/__tests__/...` | |
| E2E Playwright | `e2e/tests/...` | |

## 10. Questões abertas e próximos passos

- Dúvidas em aberto (resolver antes de sair de “Rascunho”).
- O que fica para a próxima spec (`NNN+1-…`).
