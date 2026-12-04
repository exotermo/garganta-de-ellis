# Resultado da fenda e distorção — 0.5.0

Entrega executada em 2026-10-16. O campo compacto de distorção agora curva o fundo ao redor do portal; a máscara começa como uma fenda estreita e ganha largura/profundidade aparente. Equações, configurações e limites físicos estão no [manual](fenda-espaco-tempo.md).

![Animação da fenda e da parede distorcida](imagens/fenda-gpu.gif)

Foram exportados **45 quadros nativos 960×640**, entre 0 e 3,925 s simulados. O GIF tem 720×480 e 3,75 s de apresentação, com amostragem variável para destacar disparo e abertura. Cada quadro foi renderizado duas vezes sem avançar a física; todos os pares produziram pixels idênticos no mesmo adaptador.

## Comparação no mesmo instante

![Com campo: corte estreito e linhas da parede curvas](imagens/fenda-abertura.png)

![Sem campo: máscara anterior e parede reta](imagens/fenda-sem-campo.png)

Ambos os quadros correspondem a 2,65 s simulados, abertura de aproximadamente 0,302523 e 384 partículas. A configuração de comparação muda apenas `render.rift.enabled`. A fenda estreita e a curvatura das linhas são efeitos do novo compositor; a dose, o impacto e a energia do núcleo são os mesmos.

![Abertura completa com distorção](imagens/fenda-estavel.png)

## Verificação executada

| Verificação | Resultado |
|---|---|
| Formatação / Clippy | Aprovados, com warnings como erros |
| Testes automáticos sem GPU | **48 aprovados** |
| Testes gráficos explícitos | **2 aprovados**, serializando os contextos do driver |
| Gradiente do potencial | Comparado a diferenças finitas centrais independentes em cinco pontos |
| Limites numéricos | Centro finito, suporte compacto, identidade quando fechado/desativado e deslocamento limitado a 0,45 |
| Animação | Largura monotônica, movimento temporal e repetição no mesmo estado verificados |
| Oclusão gráfica | Fundo curvado fora da abertura; sólido à frente e pixels distantes preservados |
| Fluxo anterior | Crescimento, carga, líquido, pausa e BGRA continuam cobertos |
| Build / Rustdoc | Quatro crates 0.5.0 compilados offline; documentação com warnings como erros |

O adaptador foi **llvmpipe, Vulkan por software**, Mesa 25.3.6 / LLVM 21.1.8. A tentativa inicial de compilar os dois testes gráficos simultaneamente encerrou o processo com SIGSEGV. A execução isolada passou; adicionamos um mutex aos contextos dos testes e verificamos novamente com as threads padrão, com ambos aprovados. A aplicação já usa um dispositivo por janela; essa serialização fica restrita aos testes.

O teste novo mede alteração de pixels na região externa à máscara, verifica um sólido na frente, regiões além do suporte e identidade com abertura zero. A referência numérica é `f64`, e o shader trabalha em `f32`; o ensaio gráfico não declara equivalência bit a bit entre CPU e GPU ou entre drivers.

## Reproduzir

```bash
bash scripts/check.sh --offline
bash scripts/cargo.sh test --locked --offline -p portal-desktop -- --ignored
bash scripts/run.sh desktop --config config/visual/rift.toml --backend vulkan

# Exportar uma nova sequência sem janela; pasta de saída deve ser nova
target/release/portal-desktop --gpu-demo --config config/visual/rift.toml \
  --backend vulkan --fallback --output output/gpu/minha-fenda
```

Na janela, Espaço dispara, − ativa câmera lenta e P pausa. `--fallback` foi usado apenas para os ensaios de software. Não abrimos janela nem medimos o aparelho.

Evidências: [sequência, configuração e tempos](pesquisa/fenda/report.json), [configuração sem efeito](pesquisa/fenda/sem-distorcao.toml), [quadro sem efeito](pesquisa/fenda/sem-campo.json), [checks](pesquisa/fenda/checks.txt), [testes gráficos](pesquisa/fenda/testes-graficos.txt), [build](pesquisa/fenda/build.txt), [Rustdoc](pesquisa/fenda/rustdoc.txt), [GIF](pesquisa/fenda/animation.json) e [verificação documental](pesquisa/fenda/docs-verification.json). As [fontes primárias](pesquisa/fenda/fontes.md) delimitam a física citada; o [ADR 0006](decisoes/0006-fenda-campo-compacto.md) registra a decisão visual.

O catálogo tem **40 famílias MathML**. As duas novas documentam potencial/desvio e abertura da fenda. A família 38 atualiza o uniforme para 1328 bytes; não há novas texturas ou passes. O GIF usa ffmpeg somente no ambiente de desenvolvimento.

Esta entrega implementa uma distorção gráfica, sem criar ou demonstrar uma ruptura física. A óptica de Ellis permanece estática e separada do campo artístico. O solver PBF segue CPU; condições, consumo e balística permanecem no núcleo. Medição e homologação no aparelho continuam para a última etapa.
