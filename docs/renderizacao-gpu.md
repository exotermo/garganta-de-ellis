# Renderização GPU do portal e do disparo — 0.4.0

Desde 0.7.0, o [modo de par conectado](navegacao-e-portais.md) consulta o mesmo cenário pelos dois lados e recebe a câmera da [movimentação humana](movimentacao-e-travessia.md). O uniforme total tem 1424 bytes; a sala procedural da versão 0.6.0 foi substituída pela geometria compartilhada.

Desde 0.5.0, o desktop também aplica [fenda e distorção externa](fenda-espaco-tempo.md), configuráveis em `[render.rift]`. Para reproduzir a máscara anterior, use `render.rift.enabled=false`. Abaixo está o grafo introduzido em 0.4.0, com o orçamento de uniformes atualizado.

O desktop agora reconstrói a superfície do líquido e compõe a cena em **WGSL na GPU**. A referência CPU continua disponível na CLI. O solver PBF permanece na CPU e recebe todos os ticks físicos; renderizar não avança o tempo, não muda a predição e não debita recursos.

```bash
# Cena completa; Espaço inicia a carga, − ativa câmera lenta
bash scripts/run.sh desktop --config config/visual/gpu-portal.toml --backend vulkan

# Inspeção próxima do líquido, usando o mesmo caminho GPU
bash scripts/run.sh desktop --config config/visual/liquid.toml --time-scale 0.1

# Um quadro GPU, sem janela
bash scripts/run.sh desktop --gpu-render --config config/visual/gpu-portal.toml \
  --backend vulkan --at 3.5 --output output/previews/portal-gpu.png

# Amostras da carga, do jato e da abertura; pasta de saída nova
bash scripts/run.sh desktop --gpu-demo --config config/visual/gpu-portal.toml \
  --backend vulkan --output output/gpu/meu-portal
```

`--fallback` solicita um adaptador por software para diagnóstico. `--gpu-render --at` aceita 0–20 s e observa todos os ticks anteriores. `--gpu-demo` usa amostragem variável: carga espaçada, disparo a 120 amostras/s e abertura espaçada. Seus PNGs não formam um vídeo de velocidade uniforme; o JSON registra os tempos reais. Exige carga prevista de até 18 s. Ambos disparam no tick zero e salvam configuração, comando e metadados; não são um novo formato de replay do núcleo.

F alterna informações do HUD, cena e **normais das partículas sem suavização**. P congela todos os efeitos, R reinicia partículas e recursos, C cancela/fecha. S captura o resultado GPU com brilho e texto; a leitura de pixels ocorre apenas na captura/diagnóstico. A resolução interna vem de `render.width/height`; redimensionar a janela preserva proporção com barras. `--no-optics` substitui o atlas de Ellis por uma cor constante, mantendo os efeitos.

## O que mudou visualmente

- **Carga:** câmara ilustrativa com líquido, reflexo, nível ligado à fração do reservatório e faixas ciano/violeta com fases opostas. Interseções geram cristas claras; velocidade e intensidade crescem com a carga.
- **Disparo:** partículas efetivamente emitidas pelo solver, com profundidade esférica por pixel, espessura acumulada, normais, refração contra a geometria, absorção e reflexos. Inclusões luminosas discretas decaem com idade e velocidade das partículas.
- **Impacto e abertura:** pulso radial curto no início de `OPENING`, área crescente, ondulações angulares, duas faixas de borda, faíscas procedurais, interior advectado e iluminação aproximada da parede/chão.
- **Composição:** cena em HDR linear, bloom em meia resolução, compressão tonal, vinheta discreta e HUD composto depois do brilho. O piso distante reduz a frequência do quadriculado por derivadas para conter aliasing.

As faixas de carga representam a sensação pedida de energia em conflito. Não simulam cargas elétricas, plasma ou magnetohidrodinâmica. A câmara de raio visual 0,13 m é uma representação ampliada, não um reservatório volumétrico de 120 mL. O jato mantém o volume nominal definido na configuração; visto de longe, uma dose de 15 mL é fina. Use o perfil próximo e câmera lenta para examinar gotas.

## Arquitetura e contratos

```mermaid
flowchart LR
    S[Simulação Rust f64 / passo fixo] --> P[PBF visual CPU]
    S --> U[Estado visual / uniformes]
    P --> I[Instâncias posição, raio, velocidade, idade]
    I --> D[GPU profundidade frontal]
    I --> T[GPU espessura aditiva]
    D --> B[GPU bilateral ping-pong]
    B --> C[GPU material, cena e portal HDR]
    T --> C
    U --> C
    E[Cache óptico Ellis CPU] --> C
    C --> G[GPU bloom e tone map]
    H[Texto CPU transparente] --> G
    G --> W[Superfície sRGB / PNG diagnóstico]
```

| Passo | Recurso e operação |
|---|---|
| Instâncias | 32 bytes/partícula: dois `vec4<f32>`, até o orçamento validado de 2048 |
| Profundidade | Quads instanciados conservadores; interseção exata raio/esfera; `Depth32Float` seleciona a frente; dados em `Rgba32Float` |
| Espessura | `Rgba16Float`, soma aditiva sem teste Z; caminho cortado no primeiro sólido; correção por volume representado |
| Superfície | 0–6 passes bilaterais 7×7; preservam cobertura e descontinuidades; ping-pong em `Rgba32Float` |
| Cena/material | Normais por diferenças que escolhem a menor descontinuidade; Fresnel dielétrico, Snell, Beer–Lambert e GGX; chão, parede finita e até 32 caixas |
| Portal | Centro no impacto, orientação da parede física, semieixos proporcionais a `sqrt(aperture)`; consulta ao atlas e distorção artística |
| Brilho | Extração acima de 1 e dois filtros 7×7 em meia resolução; soma ponderada ao HDR |
| Saída | `x/(1+x)` em espaço linear; texto depois do tone map; uma codificação sRGB pelo alvo |

O cache óptico integra as geodésicas na CPU uma vez e fornece três paletas ao atlas. A GPU consulta esse cache; não integra uma métrica dinâmica ou cria uma solução gravitacional. Destinos adicionais reutilizam as três paletas. O crescimento, as ondas e a advecção são escolhas artísticas.

A profundidade usa 32 bits porque, na faixa de 4 m, o espaçamento de um float de 16 bits é de aproximadamente 3,906 mm, comparável às gotas. Apenas espessura/cor/bloom usam 16 bits. Os layouts de profundidade são explicitamente **não filtrantes**; não exigem `FLOAT32_FILTERABLE` nem `FLOAT32_BLENDABLE`. O bilateral usa `textureLoad`.

Tempo visual vem de `Snapshot.time_s`; é reduzido módulo 4096 antes de converter a `f32`. Há uma possível mudança de fase nessa fronteira de cerca de 68 minutos. Nenhum efeito usa relógio de parede ou aleatoriedade nova por quadro. Determinismo de pixels é verificado no mesmo adaptador; não se promete igualdade entre drivers.

## Capacidades, custo e limites

Não foram acrescentadas dependências, compute shaders, storage buffers ou ray tracing de hardware. A inicialização confere `Rgba16Float` renderizável/filtrável/blendável, `Rgba32Float` renderizável/amostrável e saída sRGB. Backend Vulkan/GLES continua selecionável; suporte ao backend sozinho não garante esses formatos. Uma falta de capacidade retorna erro explícito. Para manter a janela em um driver sem esses formatos, use `--cpu-renderer`; esse modo calcula a referência na CPU e usa apenas o apresentador GPU anterior. A CLI CPU também continua utilizável. O GLES por software desta sessão recusou RGBA32Float renderizável; o caminho novo foi validado em Vulkan por software.

As texturas internas e o overlay consomem aproximadamente **76 bytes/pixel**, sem backbuffers da janela, alinhamento do driver, atlas, instâncias ou readback: cerca de **44,53 MiB em 960×640** e **5,57 MiB em 320×240**. Capturas alocam alvo e buffer adicionais. Por quadro são enviados `32N` bytes de instâncias, 1424 bytes de uniformes e o overlay RGBA transparente de `4WH` bytes. A cena/líquido completos não são calculados em um framebuffer CPU. Não há readback no loop normal.

Para reduzir custo, baixe resolução interna, partículas, `solver_iterations` ou `smoothing_passes`. Alterações visuais não mudam RK4, dose, envelope, carga ou predição calibrável. Esta entrega não estabelece FPS no aparelho.

A superfície é a camada frontal visível e sua espessura aproximada. Não resolve várias interfaces de líquido, cáusticas, espuma física, iluminação global, sombras completas ou reflexão de toda a cena. A refração consulta novamente os sólidos procedurais; a reflexão usa ambiente procedural. A geometria visual do dispositivo é decorativa e não foi adicionada aos sólidos do núcleo. Câmeras dentro de uma partícula não são suportadas; partículas que cruzam a câmera são recortadas. O espaço gráfico usa `f32`, alcance de 1000 m e foi exercitado em cenários de poucos metros. Câmeras devem ficar fora dos sólidos.

## Código e matemática

- [effects.rs](../crates/portal-desktop/src/effects.rs): buffers, layouts, texturas e grafo de passes.
- [scene.wgsl](../crates/portal-desktop/src/scene.wgsl), [fluid.wgsl](../crates/portal-desktop/src/fluid.wgsl): câmera, geometria e rasterização.
- [smooth.wgsl](../crates/portal-desktop/src/smooth.wgsl), [composite.wgsl](../crates/portal-desktop/src/composite.wgsl): superfície, material e efeitos.
- [bloom.wgsl](../crates/portal-desktop/src/bloom.wgsl), [post.wgsl](../crates/portal-desktop/src/post.wgsl): brilho e saída.
- [gpu.rs](../crates/portal-desktop/src/gpu.rs), [gpu_demo.rs](../crates/portal-desktop/src/gpu_demo.rs): janela, readback RGBA/BGRA, exportação e teste gráfico explícito.
- MathML: [35](matematica/35-rasterizacao-gpu/README.md), [36](matematica/36-portal-dinamico/README.md), [37](matematica/37-carga-conflito/README.md), [38](matematica/38-composicao-hdr/README.md). Material do líquido permanece na família [34](matematica/34-optica-fluido/README.md).

Consulte as [fontes verificadas](pesquisa/renderizacao-gpu.md) e o [resultado executado](resultado-gpu.md).

No modo `--touch-controls` (0.7.1), o viewport de câmera ocupa os 48% superiores da imagem. Raios e billboards usam essa mesma região; o painel é composto no overlay inferior. O modo normal mantém o viewport integral. Consulte [controles mobile](controles-mobile.md).
