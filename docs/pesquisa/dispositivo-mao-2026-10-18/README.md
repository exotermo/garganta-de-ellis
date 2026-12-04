# Dispositivo na mão — 2026-10-18 (versão 0.8.0)

## Pedido

O usuário pediu o "dispositivo na mão". O aparelho deve ter:
- o cálculo de disparo da CLI;
- uma tela de 300×300;
- propulsão simples por CO₂ ou estilo airsoft;
- navegação e mira;
- ajuste por detecção da superfície sólida próxima;
- cálculo do disparo e da energia.

Medição e homologação física continuam adiadas para o final, por decisão do usuário.

## Entregue

| Área | Arquivos | Conteúdo |
|---|---|---|
| Propulsão | `crates/portal-core/src/propulsion.rs` | `fixed`, `co2` (pressão de vapor Span–Wagner, regulador, Bernoulli com `C_d`, gás ideal, equalização sem líquido, pressão mínima) e `spring`; energia cinética, trabalho, perda e recuo |
| Aparelho | `crates/portal-core/src/handheld.rs` | Pose de pegada com visada convergente, telêmetro 4×4, nivelamento com a saída, teste de passagem do corpo, ajuste por Newton em elevação/azimute, rumo |
| Núcleo | `domain.rs`, `simulation.rs`, `config.rs` | `Command::Aim`, motivos `invalid_aim`/`propellant_depleted`, evento `propellant_used`, campos novos no `Snapshot`; `Simulation::config()` passa a ser a configuração efetiva |
| Tela | `crates/portal-render/src/device_display.rs`, `hud.rs` | Tela 300×300 composta no canto superior direito do overlay; `H` alterna; o renderer acompanha a pose |
| Desktop | `crates/portal-desktop/src/main.rs`, `effects.rs`, `controls.rs` | `--handheld`; envio do `Aim` a cada quadro com pose nova; GPU desenha o aparelho na pose do snapshot |
| CLI | `crates/portal-cli/src/main.rs`, `scripts/run.sh` | Comando `aim` (JSON + PNG opcional), sem consumo |
| Perfis | `config/handheld/co2.toml`, `config/handheld/spring.toml` | Perfil de travessia com o aparelho na mão |
| Matemática | famílias [47](../../matematica/47-propulsao-co2/README.md), [48](../../matematica/48-propulsao-mola/README.md), [49](../../matematica/49-dispositivo-mao/README.md) e [visualizador](../../matematica/index.xhtml) | Equações, unidades, hipóteses, exemplos e código |
| Manual | [dispositivo-mao.md](../../dispositivo-mao.md) | Uso, tela, regras, configuração e limites |

Perfis sem `[propulsion]`/`[handheld]` mantêm emissor, mira e velocidade configurados, com os mesmos bits. O teste `static_profiles_keep_configured_emitter_aim_and_speed` cobre isso, e os 74 testes anteriores passaram sem alteração. Os snapshots ganharam campos novos, então manifestos de replay de versões anteriores não são compatíveis, como já exigia a regra de versão exata.

## Decisões tomadas durante a implementação

- **Nivelamento com a saída.** Um teste de ponta a ponta mostrou que, mirando na altura dos olhos, o portal fica alto demais para o corpo caber. A regra `level_with_exit` desloca o alvo até a altura do centro da saída e mantém o ponto mirado na horizontal. É a interpretação adotada para o "ajuste detectando superfície sólida": o scan identifica a parede e informa se o portal e o corpo cabem.
- **Visada convergente.** A visada converge no ponto sob a cruz, sem paralaxe do bocal, que fica 0,16 m à direita e 0,15 m abaixo dos olhos.
- **Equalização sem líquido.** Na primeira versão do modelo de CO₂, o cartucho sem líquido nunca conseguia encher a dose, porque o volume do disparo (17 ml) é maior que o do cartucho (16 ml). O modelo foi corrigido para equalização isotérmica, com queda geométrica da pressão e recusa abaixo de `min_gauge_pa`.
- **Pegada visível.** A posição foi ajustada para que a câmara de 0,13 m apareça no canto inferior direito da câmera ([quadro](quadro-mao.png)).

## Verificações nesta máquina

- [Checagem completa](checagem.txt): `bash scripts/check.sh --offline` — formatação, Clippy com avisos como erros e **87 testes automáticos** passaram; os 6 gráficos ficaram ignorados.
- [Checagem anterior](checagem-antes-ajuste-teste-cli.txt): a mesma checagem falhou só no teste da CLI. O teste esperava elevação positiva e foi escrito antes do nivelamento. O teste foi ajustado ao comportamento novo, que agora verifica o alvo nivelado e o corpo passando.
- [Suíte gráfica](gpu.txt): os **6 testes gráficos** passaram com `--ignored` em Vulkan por software. O teste novo verifica o aparelho desenhado no canto inferior direito da visão em primeira pessoa. Os quadros desse teste foram exportados em [quadro-mao.png](quadro-mao.png) e [quadro-emissor-fixo.png](quadro-emissor-fixo.png), com registro em [gpu-quadros.txt](gpu-quadros.txt).
- CLI `aim`, build release: [CO₂](aim-co2.json) com a [tela](tela-co2.png), e [mola](aim-mola.json) com a [tela](tela-mola.png).
  - CO₂: 38,78 m/s, 13,54 J cinéticos, 15 J de trabalho, 0,338 g de CO₂ por disparo, 36 cargas.
  - Mola: 40 m/s e 14,4 J.
  - Os dois perfis chegam a solução convergida e nivelada, com `CORPO PASSA`.
- [Cenário com `aim`](cenario-aim.json): [simulação](simulacao-aim.txt), [eventos](eventos-aim.json) e [replay](replay-aim.txt) com `replay_matches: true`. O impacto ficou em `y=1,2476 m`, a 1,8 mm do alvo nivelado (tolerância de 2 mm).
- Teste de núcleo de ponta a ponta: mira pela pegada, disparo, `STABLE`, caminhada e travessia, no perfil CO₂.
- [Build release](build.txt): `portal-desktop` e `portal-cli` com `--locked`, sem mudança de dependências.
- [Verificador documental desta entrega](verify-docs.py), [resultado](docs-verification.json):
  - 49 famílias, MathML igual ao visualizador;
  - links locais e 77 exemplos aritméticos, incluindo os 13 novos;
  - grava apenas nesta pasta.

Testes por software, sem janela. Não houve teste na Radeon, medição de FPS, sessão RDP, display físico de 300×300 ou hardware de propulsão.

## Pendências

- Abrir no PC: `bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan`. Conferir a mira, a tela, o disparo da mão e a passagem.
- Conferir se a pegada e o tamanho do aparelho ficam bons na janela real, e ajustar `grip_offset_m` se preciso.
- Ficam para depois: abrir o portal em outras superfícies, ruído e resolução do sensor, resfriamento do CO₂, animação de recuo e medições físicas (última etapa).
