# Vários portais, portal moldado e boca líquida — 2026-12-30 (versão 0.12.0)

## Pedido

O autor compilou a 0.11.0 e mandou capturas:

> "analisando de perto o portal parece bem irrealista, quero calcular como a luz reagiria em um líquido quebrando o tecido do espaço-tempo, principalmente aqui nesses contornos, o portal não parece líquido, não interage com o terreno, se o terreno fosse plano o portal sendo líquido iria se moldar conforme o terreno, e também não é qualquer superfície que o motor aceita, deve aceitar disparar e formar o portal em qualquer superfície, por exemplo no bloco de teste e se moldar de acordo com o terreno e com o ângulo de disparo, também deve ser possível disparar quantas vezes quiser até acabar o fluido"

Nas respostas às perguntas, escolheu:

| Pergunta | Escolha |
|---|---|
| Tiro repetido | vários portais juntos |
| Travessia | por qualquer parte |
| Tamanho | ângulo e volume |
| Luz | Fresnel, refração e absorção; ondas capilares; lente da garganta por raio; anel neon atenuado |

## Entregue

| Área | Família | Conteúdo |
|---|---|---|
| Vários portais | — | `portal.max_open` (8): cada tiro abre um portal novo sem fechar os anteriores. Orçamento de energia por passo, no qual os mais antigos fecham primeiro. `Snapshot.portals`, `PortalView` e eventos com `id`. O corpo atravessa qualquer portal estável |
| Marca moldada | [57](../../matematica/57-portal-moldado/README.md) | Com `portal.drape=true`, a marca é a seção do jato projetada sobre a cena: dobra da caixa para o chão, some atrás de sólidos e se alonga com a incidência, mantendo `A = V/h_p`. Travessia por qualquer face molhada e volta pela linha do jato |
| Boca líquida | [58](../../matematica/58-optica-liquida/README.md) | Película fina com Fresnel s/p e Airy em RGB, Beer–Lambert, ondas de película livre amortecidas por Herschel–Bulkley e menisco. Lente de Ellis `α = 2K(1/ρ) − π` em volta de cada boca, com `render.rift.throat_ratio`. O neon virou um brilho fraco |

As três etapas foram entregues em branches `feature/*` (`portal-multiplo`, `portal-moldado` e `optica-liquida`), cada uma com o CI verde antes do merge em `develop`.

## O que foi executado nesta máquina

| Verificação | Resultado | Arquivo |
|---|---|---|
| `bash scripts/check.sh --offline` | formatação e Clippy sem avisos; **139 testes passam**, 11 ignorados | [check.txt](check.txt) |
| `cargo test --release -p portal-desktop -- --ignored --test-threads=1` | 8 testes gráficos (Vulkan de fallback), a medição da GPU e o dispositivo de som passam | [gpu.txt](gpu.txt) |
| `python3 -I scripts/verify-docs.py` | 58 famílias, 180 exemplos numéricos, `errors: []` | [docs-verification.json](docs-verification.json) |
| `frame_time_with_eight_mouths`, RX 580 (RADV), release, sem janela | 0, 1 e 8 bocas, três rodadas de 60 quadros | [perf-bocas.txt](perf-bocas.txt) |
| `--gpu-render` do tiro na caixa, RX 580 (RADV), sem janela | marca dobrada na abertura (1,2 s) e estável (3,0 s) | [quadros/bloco-rx580.jpg](quadros/bloco-rx580.jpg), [perfil](quadros/perfil-bloco.toml) |

O `alsa-lib-devel` 1.2.16.1 agora está instalado pelo autor. O desktop compilou sem o `alsa.pc` provisório da 0.11.0.

**Dispositivo de som.** O teste abriu a saída padrão com volume zero. Nenhum som foi ouvido.

**Janela.** A janela real não foi aberta, nem pelo RDP; os quadros são renderizações sem janela.

## Tempo de quadro da GPU (diagnóstico de desenvolvimento, não homologação)

Perfil [co2.toml](../../../config/handheld/co2.toml) sem aparelho na mão, 960×640, câmera fixa sobre a caixa. O tempo é de relógio de parede, de `update_effects` até o fim de `offscreen`, e inclui a leitura dos pixels da GPU para a CPU, que a janela não faz.

| Bocas | Média | Pior quadro |
|---|---|---|
| 0 | 3,88–3,96 ms | 6,41–6,66 ms |
| 1 (marca dobrada na caixa) | 5,61–5,63 ms | 5,93–6,39 ms |
| 8 (1 na caixa e 7 no chão) | 7,16–7,22 ms | 7,49–7,84 ms |

Cada boca a mais custa ~0,2 ms. A primeira custa ~1,7 ms, por causa da película, da vista da garganta e da lente sobre a tela inteira. As 8 bocas ficam abaixo de 8 ms, dentro do orçamento de 33 ms a 30 quadros/s.

## Quadros

![Marca dobrada na caixa: abrindo (1,2 s) e estável (3,0 s)](quadros/bloco-rx580.jpg)

- **Esquerda, abrindo.** A fenda cresce sobre a aresta da caixa e desce para o chão. A lente desloca a lateral da caixa.
- **Direita, estável.** O topo e a frente da caixa e a faixa do chão mostram a garganta através da película. O reflexo é fraco, como o de uma película de ~10 µm vista de frente. O piso distante aparece curvado pela lente.

## Problemas encontrados durante a etapa

| Problema | Causa | Solução |
|---|---|---|
| Lente com uma dobra dura no piso | o termo `α b/2` entrava de uma vez no plano da boca | peso integrado `(z + √(z² + b²))/2`, contínuo dos dois lados do plano |
| Costura na borda da elipse | `α` saltava de 1,2 rad para 0 no interior, e a guarda do raio desviado criava outro salto | `α` emendado por `smoothstep(1; 1,6; r)`; guarda removida |
| Imagens múltiplas e piso ondulado | garganta do tamanho da boca: `α → ∞` na borda | `throat_ratio = 2`, garganta com a metade do semieixo; `α(2) = 0,23 rad` |
| Lente só na entrada | o laço olhava só a marca | a frente da saída também desvia a luz |
| Nomes reservados no WGSL | `from` e `target` | renomeados |
| Tempo-limite de 20 s no Vulkan em software | a primeira compilação do shader de composição ficou maior | 120 s |
