# Resultado — movimentação e travessia 0.7.0

Execução em 2026-10-17, Linux x86_64, Rust 1.99.1. O controlador foi exercitado sem janela e a renderização usa Vulkan por software **llvmpipe, Mesa 25.3.6 / LLVM 21.1.8**. Não houve teste interativo de teclado/mouse, medição no aparelho ou homologação de FPS em GPU física.

![Ida e volta com câmera em primeira pessoa](imagens/travessia-portais.gif)

O GIF reúne 19 quadros em 720×480, a quatro quadros por segundo de reprodução. Os tempos de simulação são variáveis e estão no relatório. Os PNGs originais têm 960×640. O personagem começa diante do emissor fixo, aguarda a abertura, atravessa, observa o cenário remoto, gira e retorna pela outra boca.

![Olhando da saída para o cenário de entrada](imagens/travessia-retorno.png)

## Verificação executada

| Verificação | Resultado e evidência |
|---|---|
| Formatação, Clippy com avisos como erros e testes do workspace | **63 testes passaram**; [log](pesquisa/travessia/checks.txt) |
| Grafo GPU, fenda, par conectado e câmera atravessando/retornando | **4 testes gráficos passaram**; [log](pesquisa/travessia/testes-graficos.txt) |
| Build release dos quatro pacotes | Passou; [log](pesquisa/travessia/build.txt) |
| Documentação de API com avisos como erros | Passou; [log](pesquisa/travessia/rustdoc.txt) |
| Roteiro de travessia com o controlador e renderer do desktop | Duas passagens e retorno ao lado original; [relatório completo](pesquisa/travessia/gpu-report.json) |
| Renderização repetida sem avançar a física | 19 de 19 quadros idênticos nas duas leituras |
| Links locais, MathML e contas dos exemplos | [Verificação documental](pesquisa/travessia/docs-verification.json), reproduzível pelo [script auxiliar](pesquisa/travessia/verify-docs.py) |

Os sete testes novos do núcleo cobrem caminhada/corrida sem ganho diagonal, gravidade e altura dos olhos, caixa de 1 mm em passo de 0,05 s, salto e teto baixo, saída girada em 90° e retorno, cinco classes de rejeição, fechamento com o corpo no plano e determinismo sem consumo de recursos. Um teste de entrada verifica tecla mantida, salto consumido uma única vez e limpeza ao perder foco. O teste gráfico novo percorre entrada e saída com a pose real dos olhos e confere mudança de imagem e repetibilidade.

## Passagens observadas no roteiro

Perfil: [config/network/traversal.toml](../config/network/traversal.toml). Corpo de 1,75 m, raio 0,22 m, massa 75 kg, caminhada de 1,5 m/s e par ALPHA de 1,40 × 2,80 m.

| Evento | Tick | Tempo do tick | Posição no plano | Velocidade antes/depois | Energia cinética |
|---|---:|---:|---|---|---:|
| Entrada → saída | 1730 | 7,208333 s | Z=4 → Z=20 m | (0; 0; 1,5) m/s | 84,375 J |
| Saída → entrada | 2506 | 10,441667 s | Z=20 → Z=4 m | (≈0; 0; −1,5) m/s | 84,375 J |

Ao final de 13,5 s: duas travessias, pés aproximadamente em `(0; 0; 0,05) m`, olhando para −Z, apoiado, sem bloqueio e com velocidade zero. O dispositivo mantém uma única dose consumida, 105 mL restantes e aproximadamente 6,69115 MJ; os dois eventos de passagem não debitam outra dose ou outra carga. Essa contabilidade e a conservação instantânea da energia cinética pertencem à simulação, sem demonstração de um mecanismo físico de portal.

As diferenças verticais de cerca de `4×10⁻¹² m` vêm do arredondamento da coordenada sintética da saída. O controlador usa tolerância de chão de `10⁻⁸ m`. Na outra âncora do perfil, BETA, a boca é girada 90°; o teste do núcleo também usa essa orientação e verifica velocidade e olhar transformados.

## Reprodução

```bash
bash scripts/check.sh --offline
bash scripts/cargo.sh test --locked --offline -p portal-desktop -- --ignored --nocapture
bash scripts/run.sh desktop --walk-demo \
  --config config/network/traversal.toml --backend vulkan --fallback \
  --no-optics --output output/gpu/travessia-reproducao
```

Use uma pasta de saída nova. A demonstração grava entradas e poses por tick em `movement.json`, além de quadros e relatório. O núcleo não exige Python; o script auxiliar de documentação usa apenas a biblioteca padrão de Python para verificar XML/links e aritmética, como nas entregas anteriores. A animação foi montada com ffmpeg instalado no ambiente de desenvolvimento.

Limites implementados, controles, parâmetros e situações rejeitadas estão no [manual](movimentacao-e-travessia.md). Decisão arquitetural: [ADR 0008](decisoes/0008-corpo-e-travessia.md). Fontes: [pesquisa](pesquisa/travessia/fontes.md).
