# Resultado da implementação Rust

Data: **2026-10-16**. O motor foi implementado e executado no notebook Fedora 43 descrito no [inventário](pesquisa/ambiente-desenvolvimento.txt). Nenhum resultado abaixo corresponde a medição no Atom ou no display físico.

Este é o registro da primeira implementação, com 21 testes e 24 famílias MathML na ocasião. A entrega posterior de [calibração offline](resultado-calibracao.md) acrescenta testes, duas famílias MathML e exemplos sintéticos; os resultados históricos abaixo foram preservados.

## Entrega

Quatro pacotes Rust: domínio/física/simulação, framebuffer/HUD, CLI e janela desktop. Configuração TOML, cenários, exportação/replay, diagnóstico GPU, documentação de uso e correspondência de cada família MathML com o código. O esqueleto Python foi substituído, preservando sua configuração de referência em [legado](legado/config-python.toml).

A toolchain oficial Rust 1.99.1 foi instalada localmente em `.tools/`, sem mudança no PATH global. Dependências são fixadas em [Cargo.lock](../Cargo.lock). Os drivers do sistema não foram alterados. Bibliotecas principais resolvidas: wgpu 30.0.1, winit 0.30.13, toml 0.9.12, png 0.18.1, clap 4.6.7 e serde 1.0.229.

## Checks e testes efetivamente executados

| Verificação | Resultado |
|---|---|
| `cargo fmt --all -- --check` | Passou |
| `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` | Passou |
| `cargo test --locked --offline --workspace` | **21 testes passaram**: 17 núcleo, 3 renderer e 1 workflow CLI |
| `cargo build --locked --offline --release --workspace` | Os quatro pacotes compilaram em release |
| Documentação Rust | Gerada com `cargo doc --no-deps --workspace` |
| Cenário padrão, 70 s | Concluído; CSV, JSONL, manifesto e PNGs gerados |
| Replay | Estado final e todos os eventos reproduzidos dentro da tolerância |
| Shader/upload/readback | Offscreen Vulkan por software; diferença máxima de zero nos canais |
| Inspeção de imagem | PNG do HUD estável inspecionado nesta sessão |
| Janela interativa real | Não aberta/testada nesta sessão |
| Atom, TFT, firmware e calibração | Pendentes |

Saída completa dos checks: [checks-rust.txt](pesquisa/checks-rust.txt). Os testes incluem convergência com arrasto, localização de impacto, casos de falha, cancelamento parcial, esgotamento, oito doses, independência de FPS, restrição nula de Ellis, redução de passo/corte distante em caso não crítico, PNG roundtrip e detecção de replay adulterado.

## Execução de referência

```bash
target/release/portal-sim simulate --seconds 70 --scenario scenarios/default.json --output output/runs/validacao-rust
target/release/portal-sim replay output/runs/validacao-rust/run.json
```

| Grandeza | Resultado observado |
|---|---|
| Ticks | 16800 a 1/240 s |
| Eventos | 13 |
| Disparos | 1 |
| Tempo de voo | 0,1023894975 s |
| Impacto | `(0; 1,2493921243; 4,0000000005)` m |
| Portal estável | 60 s de tempo simulado |
| Retorno a IDLE | 65,6023894975 s |
| Fluido restante | Aproximadamente 105 mL |
| Energia restante | Aproximadamente 2,5 MJ |
| Mapa óptico | 96×96 = 9216 raios |
| Classificação óptica | 2416 transmitidos, 6800 refletidos, 0 não resolvidos nessa configuração |
| Passos ópticos totais | 20386276 |
| Maior residual nulo registrado | Aproximadamente 3,07×10⁻¹⁰ |

A energia inicial é zero, a carga chega a 10 MJ em 2 s, o disparo consome 0,5 MJ, a abertura 1 MJ e os 60 s estáveis consomem 6 MJ. A pequena diferença de ponto flutuante em relação a 2,5 MJ é esperada e está dentro da tolerância.

Arquivos de evidência preservados no repositório:

- [Manifesto completo](pesquisa/execucao-rust/run.json).
- [Resumo e estatísticas](pesquisa/execucao-rust/summary.json).
- [Eventos JSONL](pesquisa/execucao-rust/events.jsonl).
- [Resultado do replay](pesquisa/execucao-rust/replay.json).
- [Imagem do HUD](imagens/portal-estavel.png).

A pasta `output/runs/validacao-rust` também contém o CSV completo e os previews. `output/` é ignorado para evitar versionar sequências extensas; as evidências selecionadas acima foram copiadas para `docs/`.

![HUD estável exportado pelo motor](imagens/portal-estavel.png)

## Diagnóstico gráfico

```bash
target/release/portal-desktop --gpu-probe --backend vulkan --fallback --output output/previews/gpu-probe.png
```

O adaptador reportou **llvmpipe (LLVM 21.1.8, 256 bits)**, driver Mesa 25.3.6, backend Vulkan e tipo **Cpu**. O shader WGSL foi executado em textura offscreen de 320×240; os pixels lidos coincidiram com o framebuffer CPU, diferença máxima **0**. Nenhuma feature adicional de compute/ray tracing foi requerida.

Evidência: [gpu-probe.json](pesquisa/execucao-rust/gpu-probe.json). Esse teste valida a apresentação fora da tela por software. Não comprova aceleração da Iris Xe/NVIDIA, apresentação em monitor, interação por teclado, recuperação real de superfície, suporte do Atom ou taxa do TFT. GLES foi compilado; não foi homologado por execução nesta sessão.

## Predição e incerteza local

```bash
target/release/portal-sim predict --speed-sigma 1 --angle-sigma-degrees 0.5
```

O comando reproduziu o impacto nominal e calculou desvios locais aproximados de **0,03491 m em X** e **0,03500 m em Y** para as entradas independentes assumidas. O eixo normal à parede apresentou resíduo numérico pequeno, pois o impacto é condicionado àquele plano.

Evidência: [predict.json](pesquisa/execucao-rust/predict.json). Esses números não são um erro experimental medido ou uma precisão garantida: dependem das variâncias fornecidas, do modelo efetivo e da linearização. Vento, forma do fluido e sensores não foram automaticamente calibrados.

## Desempenho local

O [benchmark](pesquisa/execucao-rust/benchmark.json) registra 100 mil ticks do núcleo em release nesta máquina, com percentis e duração. É uma medição preliminar única, predominantemente de carga/estabilidade e contadores; inclui overhead do relógio e do harness. Não mede óptica por quadro, HUD, GPU, comportamento térmico ou Atom.

O [resumo](pesquisa/execucao-rust/summary.json) registra separadamente o tempo de inicialização óptica e o tempo da simulação/exportação. O mapa é construído uma vez e reutilizado; não confundir custo inicial com custo de um quadro. O protocolo sustentado de homologação continua em [validação e desempenho](validacao-e-desempenho.md).

## Próximas verificações materiais

1. Executar janela local, controles, resize e recuperação com os drivers do equipamento.
2. Coletar o inventário do Atom e repetir diagnóstico/medição sustentada nele.
3. Identificar controlador/barramento do display e implementar o adaptador físico.
4. Medir fluido, velocidade e sensores; separar ajuste e validação experimental.
5. Avaliar câmera móvel, LUT radial ou paralelismo somente após necessidade medida.

O motor funcional e suas ferramentas estão disponíveis. A simulação permanece uma previsão dos modelos declarados, com limites e regras fictícias documentados.

## Conferência final da documentação

Foram conferidos 373 links locais, os 24 arquivos MathML com 89 linhas de equações/relações, a correspondência com o visualizador XHTML e 29 contas de referência. A verificação estrutural terminou sem erros. Os scripts shell passaram na análise sintática. A documentação Rust foi gerada com warnings tratados como erro.
