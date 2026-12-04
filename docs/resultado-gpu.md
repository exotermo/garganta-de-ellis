# Resultado da renderização GPU — 0.4.0

Entrega executada em 2026-10-16. Superfície do líquido, material, cena, portal e pós-processamento agora usam passes WGSL. O solver PBF continua na CPU. O [manual](renderizacao-gpu.md) explica a divisão, os parâmetros, os requisitos e as limitações.

![Carga, disparo e abertura GPU](imagens/portal-gpu.gif)

O GIF tem **45 quadros, 720×480 e 3,75 s** de apresentação. Foi produzido dos PNGs nativos 960×640; usa amostragem variável para alongar visualmente o disparo. Não representa velocidade física uniforme. O ensaio percorreu 0–3,925 s simulados: Idle, Charging, Firing, InFlight, Opening e Stable. Não exercitou o encerramento completo do ciclo nesta sequência; o núcleo continua coberto pelos testes anteriores.

## Evidência observada

| Item | Resultado |
|---|---|
| Formatação / Clippy | Aprovados; warnings tratados como erros |
| Testes sem depender de GPU | **44 aprovados**; teste gráfico ignorado por padrão |
| Teste gráfico explícito | **1 aprovado** em Vulkan fallback; crescimento, carga, parede ocluindo líquido, líquido à frente, pausa e BGRA→RGBA |
| Build release | Quatro crates 0.4.0 compilados offline com lockfile |
| Rustdoc | Workspace sem dependências documentado com warnings como erros |
| Sequência GPU | 45 PNGs e relatório; todos os quadros renderizados duas vezes com pixels idênticos sem avanço físico |
| Material próximo | Disparo do perfil macro renderizado fora da tela em Vulkan |
| Apresentador legado | Probes Vulkan e GLES aprovados com diferença máxima de zero por canal; caminho usado por `--cpu-renderer` |
| GLES com efeitos | Recusado explicitamente: RGBA32Float sem uso renderizável no adaptador disponível |

O adaptador do ensaio foi **llvmpipe (LLVM 21.1.8), Vulkan, Mesa 25.3.6**, classificado como CPU pelo wgpu. Isso executa e valida os shaders e o grafo, mas não fornece desempenho de uma GPU física. Não abrimos janela nem qualificamos monitor, Atom ou aparelho.

Em 2,00833 s há 91 partículas emitidas em voo; em 2,10833 s há 384 e a abertura começou. O último quadro tem abertura 1 e estado Stable. Esses tempos e contagens são saídas deste perfil sintético, não medições experimentais do dispositivo.

## Quadros inspecionados

![Carga com fluxos opostos](imagens/gpu-carga.png)

Faixas ciano/violeta cruzam o líquido da câmara, com cristas luminosas. A esfera é uma representação ampliada, não volume real de reservatório. O nível segue a fração de fluido e o brilho de carga segue o estado/energia.

![Disparo GPU](imagens/gpu-disparo.png)

O jato fino acompanha as partículas efetivamente emitidas, com a dose definida no núcleo. A imagem não usa uma linha de trajetória desenhada para substituir o líquido.

![Crescimento do portal](imagens/gpu-abertura.png)

![Portal estável](imagens/gpu-estavel.png)

O semieixo cresce com a raiz da abertura, com ondulações e faíscas na borda. Interior e iluminação são procedurais; o mapa de direções de Ellis permanece em cache CPU.

![Líquido GPU próximo do impacto](imagens/gpu-fluido-macro.png)

O perfil próximo permite observar superfície, gotas, reflexão e refração. Neste quadro o pulso de impacto já começou; o halo forte é uma escolha de arte.

## Reproduzir e consultar

```bash
bash scripts/check.sh --offline
bash scripts/cargo.sh test --locked --offline -p portal-desktop -- --ignored
bash scripts/cargo.sh build --locked --offline --release --workspace
target/release/portal-desktop --gpu-demo --config config/visual/gpu-portal.toml \
  --backend vulkan --fallback --output output/gpu/nova-sequencia
```

Remova `--fallback` para usar o adaptador selecionado pelo driver no seu computador. Para a janela: `bash scripts/run.sh desktop --config config/visual/gpu-portal.toml --backend vulkan`. Pressione Espaço; − reduz o tempo para 0,1×. Para preservar o renderer anterior em drivers sem os formatos, acrescente `--cpu-renderer`.

Arquivos: [relatório com configuração e tempos](pesquisa/gpu/report.json), [material próximo](pesquisa/gpu/macro.json), [probe Vulkan](pesquisa/gpu/probe.json), [probe GLES](pesquisa/gpu/probe-gl.json), [erro GLES](pesquisa/gpu/gl-error.txt), [checks](pesquisa/gpu/checks.txt), [teste gráfico](pesquisa/gpu/teste-grafico.txt), [build](pesquisa/gpu/build.txt), [Rustdoc](pesquisa/gpu/rustdoc.txt), [metadados do GIF](pesquisa/gpu/animation.json) e [verificação documental](pesquisa/gpu/docs-verification.json). O [verificador](pesquisa/gpu/verify-docs.py) usa apenas a biblioteca padrão do Python e é uma ferramenta opcional de documentação, sem participação no motor Rust. Execute `python3 docs/pesquisa/gpu/verify-docs.py` na raiz.

O GIF foi gerado com ffmpeg instalado no ambiente de desenvolvimento; não foi adicionada dependência ao motor Rust. A documentação reúne **38 famílias MathML**, incluindo rasterização GPU, portal dinâmico, carga em conflito e composição HDR. Fontes primárias e decisões estão na [pesquisa](pesquisa/renderizacao-gpu.md) e no [ADR 0005](decisoes/0005-superficie-gpu.md).

Não há solver GPU, iluminação global, cáusticas ou material calibrado nesta entrega. As partículas continuam sendo o modelo visual e não substituem a predição balística. Compatibilidade de janela, FPS, consumo e temperatura no aparelho ficam para a última etapa, como solicitado.
