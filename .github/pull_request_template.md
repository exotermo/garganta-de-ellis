## O que muda

<!-- Uma ou duas frases. Qual problema, qual decisão. -->

## Tipo

- [ ] `feat` — recurso novo
- [ ] `fix` — correção
- [ ] `docs` — documentação/matemática
- [ ] `ci` / `chore` / `refactor` / `test`

## Checklist (ver CONTRIBUTING.md e AGENTS.md)

- [ ] `bash scripts/check.sh` passa (formatação, Clippy, testes)
- [ ] Testes gráficos rodados com `--ignored`, se mudou shader, GPU ou desktop
- [ ] Cálculo novo documentado na família MathML e em `docs/matematica/index.xhtml`
- [ ] `python3 -I scripts/verify-docs.py` sem erros
- [ ] `docs/CONTEXTO.md` e `CHANGELOG.md` (seção "Não lançado") atualizados
- [ ] Sem dependência nova ou atualizada sem motivo registrado
- [ ] Portal, campo e distorção continuam descritos como hipótese, não como previsão
- [ ] Commits assinadas

## Como foi testado

<!-- O que rodou de fato: comandos, perfis, adaptador (software × GPU física), janela/RDP. -->
