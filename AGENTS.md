# Orientações para trabalhar no portal-sim

## Retomar o projeto

Leia [docs/CONTEXTO.md](docs/CONTEXTO.md) e [README.md](README.md) antes de alterar o projeto. Consulte os manuais do recurso envolvido; não é necessário carregar toda a documentação histórica em cada tarefa. Para outra máquina, siga [docs/TRANSFERENCIA.md](docs/TRANSFERENCIA.md).

O usuário se comunica em português e é desenvolvedor full stack, com pouca experiência prévia em Rust e APIs gráficas. Explique decisões de forma concreta e prossiga com o trabalho já autorizado. Preserve alterações existentes; confirme o estado real dos arquivos e do Git antes de substituir trabalho.

## Decisões que devem permanecer

- O motor é Rust, organizado em `portal-core`, `portal-render`, `portal-cli` e `portal-desktop`. Não introduza runtime Python no motor. Os verificadores documentais existentes usam Python apenas como ferramenta opcional de desenvolvimento.
- O núcleo usa `f64`, unidades SI e passo fixo determinístico, sem dependência de janela, GPU ou relógio de parede. O PBF visual permanece na CPU; superfície, material e efeitos do desktop usam wgpu/WGSL.
- Simulação de portal, orçamento do campo e distorção visual são hipóteses/regras de projeto. Não os apresente como previsão validada de criação de wormholes. Fases opostas têm energia positiva contabilizada; não criar ou cancelar energia por identidade de fase.
- Medições, calibração física e homologação no dispositivo alvo ficam para a última etapa, por decisão do usuário. Diagnósticos de desenvolvimento no PC são distintos dessa homologação.
- Preserve os modos de teclado, mouse de desktop e botões mobile. Mouse/RDP precisa continuar utilizável por eventos absolutos, sem exigir captura de cursor.
- Documente novos cálculos nas respectivas pastas MathML, com unidades, hipóteses, exemplo e correspondência no código. Atualize a cópia de `docs/matematica/index.xhtml` ao mudar uma equação.

## Implementação e verificação

- Consulte `Cargo.toml`, `Cargo.lock` e `rust-toolchain.toml`; não atualize versões ou dependências incidentalmente. `unsafe` é proibido no workspace.
- Use `rg` para localizar código. Mantenha regras físicas no núcleo, composição visual no renderer e entrada/janela no desktop.
- Em Linux, use `bash scripts/cargo.sh` e `bash scripts/run.sh`; o wrapper prefere a instalação local em `.tools/`. Essa instalação não acompanha o pacote de transferência. No Windows nativo, use Cargo diretamente conforme o guia.
- Checagem padrão: `bash scripts/check.sh --offline` quando toolchain e dependências já estiverem disponíveis. Em máquina nova, prepare as dependências antes de usar `--offline`.
- Verifique a documentação com `python3 -I scripts/verify-docs.py` (só leitura). Não rode os `verify-docs.py` de `docs/pesquisa/*`: eles gravam nas pastas históricas.
- Execute testes relevantes quando alterar comportamento. Testes gráficos marcados `ignored` exigem adaptador apropriado e execução explícita; não confundir Vulkan por software com GPU física, FPS homologado ou teste de janela/RDP.
- Não execute homologação física, instale drivers ou altere configurações globais apenas para repetir resultados históricos. Inspecione o ambiente atual e descreva o que foi efetivamente testado.
- Resultados em `docs/pesquisa/` e `docs/resultado-*.md` pertencem às versões registradas. Preserve os relatórios históricos; salve evidências novas separadamente.
- O replay exige versão exata do motor. Não alegue compatibilidade de manifestos antigos sem conferir o contrato implementado.

## Repositório e commits

- Repositório: `https://github.com/exotermo/garganta-de-ellis`. Siga o Git Flow descrito em [CONTRIBUTING.md](CONTRIBUTING.md): trabalho em `feature/*` a partir de `develop`; `main` só por `release/*` ou `hotfix/*`, com tag assinada.
- Toda commit e tag é assinada (SSH). Não desative `commit.gpgsign`, não use `--no-verify` e não reescreva história publicada.
- Mensagens em Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`, `refactor:`, `test:`).
- Atualize o `CHANGELOG.md` (seção "Não lançado") junto com o código.

## Manter o contexto portátil

Ao concluir mudanças relevantes, atualize `docs/CONTEXTO.md` com versão, decisão tomada, arquivos principais, verificações executadas e pendências reais. Atualize o README/manual quando mudar o uso. Registre resultados novos como novos resultados, sem transformar planos em funcionalidades entregues.

O contexto portátil não é o histórico integral da conversa. Não dependa de caminhos da máquina anterior, de `~/.codex`, de uma sessão antiga ou de arquivos gerados em `output/` para compreender o projeto. Não copie credenciais de autenticação para o repositório ou para pacotes de transferência.
