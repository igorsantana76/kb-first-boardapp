## Resumo

<!-- O que mudou e por quê (2–5 linhas). -->

## Spec e contexto

- Spec: `docs/specs/NNN-nome.md` (ou “sem mudança de comportamento”)
- Issue / ADR relacionado:

## Como testar

<!-- Passos manuais ou comandos que provam a mudança. -->

## Checklist — Definição de Pronto (ver AGENTS.md)

- [ ] Spec criada/atualizada em `docs/specs/` (ou não se aplica)
- [ ] `docs/ubiquitous-language.md` e `README.md` atualizados quando necessário
- [ ] Migração nova em `backend/migrations/` (nunca editar migração aplicada)
- [ ] Rotas alteradas com anotações Utoipa atualizadas (`/openapi.json` e `/scalar` corretos)
- [ ] Backend: sem `unwrap`/`expect` em handlers, SQL parametrizado, envelope de erro
- [ ] Frontend: somente Runes, TypeScript estrito, acessibilidade, alvos de 44px, textos em pt-BR
- [ ] Atalhos/UX refletidos na colinha, na ajuda e no tutorial (se aplicável)
- [ ] Testes adicionados/atualizados (unitário, integração, E2E)
- [ ] `make lint` verde
- [ ] `make test` verde
- [ ] `make demo` (ou `make test-e2e`) verde

## Verificação

<!-- Resumo dos comandos executados e resultado (ex.: 18 + 30 + 9 testes; E2E 7/7). -->
