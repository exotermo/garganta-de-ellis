# Fluido na superfície, desempenho e portal perto das bordas — 2026-12-29 (versão 0.10.0)

## Pedido

O autor gravou a tela com o perfil de CO₂ e Vulkan e relatou três problemas:

- a simulação de fluido travava muito na abertura do portal;
- a animação do fluido precisava melhorar, já que ele sai pressurizado por CO₂ da arma e vai até o alvo;
- perto de quinas o disparo não saía (`BLOQ SURFACETOOSMALL`). Como é um fluido, ele deveria se adaptar à superfície atingida.

## Diagnóstico

- **Travamento.** Na gravação, o quadro passava de ~3 ms para 240–318 ms durante ~2,4 s, e o atraso acumulado chegava a 0,37 s. A causa era o fluido na CPU, não a GPU. Por disparo, 384 partículas a 480 Hz; a vizinhança era remontada 6 vezes por subpasso num `HashMap` com SipHash e alocação por célula. Além disso, o líquido quicava na parede e continuava ativo no chão.
- **Animação.** O jato contínuo e fino está correto para este gel: `Oh≈360`, e a quebra de Weber só ocorreria depois de quilômetros ([família 51](../../matematica/51-pelicula-molhamento/README.md)). O que estava errado era o líquido não molhar a parede: na 0.9.1, só 2 a 4 das 384 partículas ficavam nela.
- **Bordas.** A abertura de 1,40 × 2,80 m precisava caber centrada no ponto de impacto.

## Entregue

| Área | Arquivos | Conteúdo |
|---|---|---|
| Desempenho | `crates/portal-render/src/liquid.rs` | Vizinhança uma vez por subpasso, numa tabela de hash espacial com ordenação por contagem, testada contra a versão por células (mesmas vizinhas, mesma ordem). Subpassos de 1/240 s e partículas assentadas fora do cálculo de pressão |
| Película | `liquid.rs`, [família 51](../../matematica/51-pelicula-molhamento/README.md) | Molhamento das faces, drenagem de Nusselt para lei de potência, relaxação viscosa e saída pela borda. Chave `render.liquid.adhesion` |
| Imagem | `crates/portal-desktop/src/composite.wgsl`, `effects.rs` | Escurecimento da parede molhada (Lekner–Dorf) e nuvem de condensação do CO₂ na boca do cano ([família 47](../../matematica/47-propulsao-co2/README.md)) |
| Bordas | `physics/ballistics.rs`, `firing.rs`, `simulation.rs`, `handheld.rs`, `config.rs`, [família 52](../../matematica/52-ancoragem-borda/README.md) | `portal.slide_to_fit` e `portal.anchor_margin_m`; `opening_center` no evento `impact`; `PORTAL AJUSTADO` na tela |
| Perfis | `config/handheld/*.toml`, `config/network/{mobile,traversal}.toml` | `slide_to_fit=true`, `anchor_margin_m=0.10`; `config/default.toml` mantém o comportamento antigo |
| Testes | `crates/portal-core/tests/anchor.rs`, `crates/portal-render/tests/liquid.rs`, `liquid_perf.rs` | 3 do núcleo, 2 do fluido, 1 de vizinhança (unitário) e 1 medição `--ignored` |

## Medição do fluido (diagnóstico de desenvolvimento, não homologação)

[`liquid_perf.rs`](../../../crates/portal-render/tests/liquid_perf.rs) roda o perfil [co2.toml](../../../config/handheld/co2.toml) sem janela a 30 quadros/s, em release, nesta máquina. Ele mede o núcleo, o fluido e o overlay de cada quadro. O "antes" é a `develop` da 0.9.1, compilada numa worktree separada com o mesmo teste copiado.

| Versão | Média do fluido | Pior quadro | Quadros acima de 33 ms | Partículas na parede depois do impacto |
|---|---|---|---|---|
| 0.9.1 | 24,73 ms | 61,23 ms | 74 de 120 | 2 a 4 |
| 0.10.0 | 1,51 ms | 23,44 ms (o quadro do impacto) | 0 de 120 | 384, todas assentadas |

Registros: [antes](perf-antes.txt), [depois](perf-depois.txt), e cada quadro em [antes](perf-antes-todos.txt) e [depois](perf-depois-todos.txt). Os tempos são da CPU deste PC. Na máquina do vídeo o custo era ~7 a 8 vezes maior, e a melhora relativa deve ser parecida, mas isso **não** foi medido lá.

## Portal perto da borda

`portal-sim aim --config config/handheld/co2.toml --from 0.2,1.4,0.4 --to 1.7,1.3,4.0`: uma marca a 0,3 m da borda direita da parede.

- **0.9.1** ([saída](aim-antes.json)): `reasons: ["surface_too_small"]`, `portal_fits: false`.
- **0.10.0** ([saída](aim-depois.json)): `reasons: []`, `opening_center_m.x = 1.3`, `portal_adjusted: true`, `portal_fits: true`.

O teste de ponta a ponta em `anchor.rs` dispara, voa, atinge a marca e abre o portal com o centro em `x=1,3 m`.

## Quadros

`portal-desktop --config config/handheld/co2.toml --gpu-demo --backend vulkan`, 960×640, sem janela. O adaptador escolhido foi a **AMD Radeon RX 580 (RADV)** deste PC, nas duas versões ([relatório 0.9.1](quadros/report-antes.json), [relatório 0.10.0](quadros/report-depois.json)). As duas versões reportam `version` 0.9.1, porque o número só muda no `release/0.10.0`.

![Antes (esquerda) e depois (direita): jato em voo, nuvem de CO₂, abertura e portal estável](quadros/comparacao.jpg)

| Quadro | Tempo | 0.9.1 | 0.10.0 |
|---|---|---|---|
| 8 | 2,317 s, em voo | [antes](quadros/antes-0008.jpg) | [depois](quadros/depois-0008.jpg): jato igual |
| 14 | 2,367 s, impacto | [antes](quadros/antes-0014.jpg) | [depois](quadros/depois-0014.jpg): nuvem de CO₂ na boca, à esquerda |
| 24 | 2,717 s, abrindo | [antes](quadros/antes-0024.jpg) | [depois](quadros/depois-0024.jpg): resto da nuvem se dissipando |
| 40 | 3,917 s, estável | [antes](quadros/antes-0040.jpg) | [depois](quadros/depois-0040.jpg): igual; a mancha não aparece dentro da boca aberta |

## Verificações nesta máquina

| Verificação | Resultado |
|---|---|
| `bash scripts/check.sh --offline` | [OK](check.txt): formatação, Clippy, **105 testes**, 7 ignorados |
| `bash scripts/cargo.sh test --offline --locked -p portal-desktop -- --ignored --test-threads=1` | [6/6](gpu.txt), no adaptador de fallback (llvmpipe, Vulkan por software), como os testes exigem |
| `python3 -I scripts/verify-docs.py` | `errors: []`, 52 famílias, 129 exemplos numéricos |
| `--gpu-demo` 0.9.1 × 0.10.0 | Quadros acima, na RX 580 sem janela |

**Não testado:** janela de verdade, RDP, celular, FPS na janela, o PC do vídeo e o aparelho físico. A homologação física continua na última etapa.

## Desvios em relação ao plano

- **Raio da mancha.** O plano previa ancorar a abertura na borda da película. Mas a mancha tem só ~2,7 cm de raio, então a regra adotada exige que a marca fique dentro da elipse, a `anchor_margin_m` da borda.
- **Passo do fluido.** Em vez de um passo adaptativo pela condição de CFL, ficaram subpassos fixos de 1/240 s mais o assentamento. Isso mantém o resultado determinístico e já resolveu o custo.
- **Sem orçamento por relógio de parede.** O núcleo e os efeitos não dependem do tempo real, para não quebrar a reprodutibilidade.
