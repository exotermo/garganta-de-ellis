# Calibração offline do modelo efetivo

O fluxo de calibração está implementado em Rust, sem GPU, sensores ou dependência de Python. A medição e a homologação no aparelho ficam para a última etapa, conforme a decisão de 2026-10-16. Por enquanto, o conjunto disponível é **sintético**: serve para verificar o ajuste e a avaliação, sem estabelecer precisão física.

## Executar agora

```bash
# Gerar observações sintéticas e ajustar uma configuração candidata
bash scripts/run.sh calibration-demo --output output/calibration/demo

# Ajustar o exemplo versionado, sem consultar os parâmetros verdadeiros
bash scripts/run.sh calibrate --data calibration/examples/synthetic.json --output output/calibration/example

# Alternativa robusta: cada resíduo de coordenada recebe perda de Huber
bash scripts/run.sh calibrate --data calibration/examples/synthetic.json --loss huber --output output/calibration/huber

# Conferir e experimentar a candidata explicitamente
bash scripts/run.sh check --config output/calibration/demo/candidate.toml
bash scripts/run.sh predict --config output/calibration/demo/candidate.toml
```

Cada saída exige uma **pasta nova**. `config/default.toml` permanece como referência não calibrada. A candidata não é aplicada automaticamente. Os scripts compilam em release; acrescente `--offline` ao comando Cargo diretamente se precisar impedir acesso à rede:

```bash
bash scripts/cargo.sh run --locked --offline --release -p portal-cli -- calibration-demo --output output/calibration/offline
```

## Parâmetros e hipóteses

| Quantidade | Tratamento |
|---|---|
| Velocidade inicial global, m/s | Ajustada em `--fit both` ou `--fit speed` |
| Coeficiente de arrasto efetivo, adimensional | Ajustado em `--fit both` ou `--fit drag` |
| Dose global, mL | Média de pelo menos duas observações de volume do grupo `fit`; sem observações, preserva a configuração |
| Posição do bico e direção de cada disparo | Entradas conhecidas de cada disparo; direção normalizada pelo motor |
| Gravidade, densidades e vento | Fixos na configuração base, registrados no relatório |
| Reologia, pressão, fragmentação e forma do jato | Não inferidas pelo ajuste desta versão |

Cada trajetória usa o mesmo volume médio e os mesmos parâmetros globais da candidata exportada. Não usamos o volume observado de cada disparo como massa individual: isso criaria previsões que a configuração global não reproduziria. O desvio padrão amostral do volume descreve repetibilidade das observações; não é intervalo de confiança da média.

O modelo integra voo livre com o mesmo RK4 do motor. As amostras precisam anteceder o **primeiro contato real**. A parede virtual do cenário não participa do ajuste. O modelo não reconhece automaticamente fragmentação, contato ou dados de múltiplas condições. Um conjunto deve representar a mesma combinação de fluido, bico, pressão de operação e ambiente; condições distintas exigem conjuntos e candidatas distintos.

Sem densidade/área/volume conhecidos, um `C_d` ajustado pode absorver seus erros. Alterações de velocidade e arrasto podem compensar-se em observações pouco informativas; verificar condicionamento e incluir tempos de voo suficientemente distintos. O diagnóstico de posto é local, não prova unicidade global. A necessidade de verificar o Jacobiano e as hipóteses de covariância aparece na [documentação primária do Ceres](https://ceres-solver.readthedocs.io/latest/nnls_covariance.html).

## Contrato dos dados

O arquivo é JSON, `schema_version: 1`, com `origin` obrigatório (`synthetic` ou `experimental`) e `provenance` obrigatório descrevendo origem, condições e processamento. O [exemplo completo](../calibration/examples/synthetic.json) possui quatro disparos de ajuste e dois de validação, com dez posições por disparo. A [verdade sintética](../calibration/examples/synthetic-truth.toml) fica separada e não entra no solver.

Formato de um disparo, a inserir em `shots` de um conjunto completo:

```json
{
  "id": "ensaio-A-01",
  "split": "fit",
  "launch_time_s": 0.0,
  "emitter_m": {"x": 0.0, "y": 1.3, "z": 0.0},
  "aim": {"x": 0.0, "y": 0.0, "z": 1.0},
  "measured_volume_ml": 18.0,
  "observations": [
    {"time_s": 0.025, "position_m": {"x": 0.0, "y": 1.2969, "z": 1.13}, "sigma_m": 0.002}
  ]
}
```

Os números desse fragmento são ilustrativos. Não os classifique como experimentais. O documento completo precisa de ao menos dois disparos `fit` e um `validation`.

Com [rajadas temporais](ambiente-e-disparo.md), `launch_time_s` é obrigatório por disparo: é o instante absoluto de saída do bico, no mesmo relógio da fase de vento. Sem rajadas, é opcional e sua ausência assume zero. Os tempos de posição permanecem relativos a esse lançamento. As condições ambientais são comuns ao conjunto e vêm da configuração base; não inferimos vento/atmosfera junto com velocidade e arrasto.

As posições usam metros no mesmo referencial da configuração: +Y para cima, +Z para frente, +X lateral. `time_s` começa na saída do fluido do bico, **não no acionamento do gatilho**, e precisa ser estritamente crescente, positivo e limitado a `max_flight_s`. Não ajustamos atraso temporal ou orientação desconhecida. `sigma_m` é uma escala positiva por coordenada; a ponderação supõe a mesma escala nos três eixos de cada observação. Ela não modela incerteza no tempo, na pose nem correlação entre posições extraídas do mesmo vídeo.

IDs são únicos entre todos os disparos; não podem conter caracteres de controle. A divisão é feita por **disparo inteiro**, definida antes do ajuste. Não dividir quadros do mesmo disparo entre `fit` e `validation`, nem renomear cópias para contornar a validação. O motor verifica IDs, mas não consegue reconhecer dois registros do mesmo disparo físico.

Limites de trabalho: 8 MiB na CLI, até 256 disparos, até 1024 posições por disparo, 10000 no total e orçamento estimado de 200000 passos por avaliação do conjunto completo. `sigma_m` fica entre 1 µm e 1000 m. Campos desconhecidos são rejeitados. Volume é opcional (`null` ou campo ausente), positivo e limitado ao reservatório configurado. Uma única observação de volume em `fit` é recusada; com duas ou mais, exige-se também observação independente de volume em `validation` para aprovação.

## Método implementado

O resíduo de cada coordenada é `(previsão − observação)/sigma_m`. Minimizamos a soma dos quadrados ponderados ou a perda de Huber. Ajustes não lineares exigem iteração, podem depender da inicialização e são sensíveis a observações extremas; esses limites estão descritos pelo [NIST](https://www.itl.nist.gov/div898/handbook/pmd/section1/pmd142.htm). A [perda de Huber documentada pelo Ceres](https://ceres-solver.readthedocs.io/latest/nnls_modeling.html) inspira a opção robusta; a implementação aqui é própria, em Rust, sem dependência do Ceres.

O algoritmo normaliza os parâmetros livres em `[0,1]`, avalia a configuração inicial projetada nos limites e uma grade determinística de sete valores por parâmetro. Em seguida aplica passos de Levenberg–Marquardt com Jacobiano por diferenças finitas de `1e-5` na coordenada normalizada. Próximo ao limite, o intervalo da diferença é truncado ao domínio. O sistema linear tem dimensão um ou dois e usa `H = Jᵀ W J`, `g = Jᵀ W r` e amortecimento diagonal. O peso de Huber é `1` para `|r|≤δ` e `δ/|r|` fora desse intervalo; nenhuma amostra é excluída.

Cada iteração tenta até 12 amortecimentos, aceita somente redução da função objetivo e projeta o candidato nos limites. A convergência é um critério numérico local de gradiente, passo projetado ou redução do objetivo, registrado em `termination`. Um passo pequeno só indica convergência se também houver gradiente projetado pequeno; amortecimento alto sozinho pode produzir `damping_stalled`, que reprova o ajuste. A parada por redução pequena do objetivo exige amortecimento moderado. Candidatos com arrasto não resolvido pelo passo são descartados; se nenhum for viável, a execução falha. O limite padrão é 60 iterações, configurável entre 1 e 100, com teto de 2000 avaliações. A grade e os critérios não garantem mínimo global. As equações estão nas pastas [25 — ajuste](matematica/25-ajuste-parametros/README.md) e [26 — avaliação](matematica/26-validacao-calibracao/README.md).

Para preservar os valores `f64` ao exportar e reler observações, ativamos `serde_json/float_roundtrip`; o teste de integração recalibra a exportação e compara a candidata no mesmo ambiente. Isso não promete igualdade binária entre plataformas ou versões do motor.

## Critérios de aprovação

Todos os critérios abaixo são **escolhas deste projeto**, não limites metrológicos comprovados nem recomendações normativas:

| Critério | Valor padrão |
|---|---|
| RMSE espacial dos disparos `validation` | ≤ 0,020 m; configurável por `--max-validation-rmse-m` |
| Comparação com a configuração base | RMSE de validação não piora mais que 1e-7 m |
| Verificação numérica com passo `h/2` | Maior diferença espacial entre previsões ≤ 0,001 m |
| Convergência do otimizador | Necessária |
| Identificabilidade local | Jacobiano com posto completo e condição ≤ 1e6 nas coordenadas normalizadas |
| Distância ao limite de busca | Cada parâmetro livre deve ficar a mais de 1e-4 do limite normalizado |
| RMSE de volume em `validation`, quando a dose é ajustada | ≤ 0,100 mL; configurável por `--max-validation-volume-rmse-ml`; exige ao menos uma observação |

Limites de busca padrão: velocidade `[1,200]` m/s, arrasto `[0,3]`. Modifique com `--speed-min`, `--speed-max`, `--drag-min`, `--drag-max` quando houver fundamento. Um ótimo no limite pede investigação; aumentar limites até obter aprovação não comprova validade. Em ajuste de um parâmetro, a coluna do Jacobiano precisa ter norma quadrática acima de `1e-16`; a condição reportada é 1. Em dois parâmetros, usamos os autovalores de `JᵀJ` e a correlação das colunas.

`acceptance_passed` representa apenas essas verificações. `experimental_calibration` só fica verdadeiro com aprovação e `origin: experimental`, que é uma declaração do responsável pelo conjunto. O software não autentica a procedência das observações. Os relatórios não fornecem intervalos de confiança nem propagam automaticamente incerteza da calibração para `predict`.

Avalie também resíduos por tempo/direção e mudanças nas condições; RMSE baixo não exclui erro sistemático. O [NIST recomenda examinar resíduos e adequação do modelo](https://www.itl.nist.gov/div898/handbook/mpc/section3/mpc365.htm). Se o conjunto de validação for usado repetidamente para escolher modelos/limites, reserve novos disparos para avaliação final independente quando a medição física ocorrer.

## Arquivos e falhas

| Arquivo | Conteúdo |
|---|---|
| `report.json` | Opções, procedência, configuração base/candidata, métricas antes/depois, volume, convergência, condição, verificação de passo, critérios e resíduos |
| `residuals.csv` | Uma linha por posição: disparo, grupo, tempo, observado, previsto, erro, norma e sigma |
| `observations.json` | Cópia normalizada dos dados efetivamente usados |
| `base.toml` | Configuração resolvida antes do ajuste |
| `candidate.toml` | Candidata completa, inclusive quando rejeitada, com estado de aprovação no comentário inicial |
| `execution.json` | Versão do motor, arquitetura e SO |
| `synthetic-truth.toml` | Apenas no demo; parâmetros usados pelo gerador |

Entrada inválida falha antes de criar a saída. Rejeição pelos critérios preserva relatório/candidata e retorna código 1; sucesso retorna 0. Erro de escrita pode deixar uma pasta incompleta, que não será reutilizada. Diagnósticos não finitos/arrasto não resolvido retornam erro, sem substituir a configuração ativa.

## Evidência e próximos trabalhos

O [resultado da calibração](resultado-calibracao.md) registra os testes e o ensaio sintético efetivamente executados. O [diretório de exemplos](../calibration/README.md) explica a procedência dos dados. O código fica em [portal-core/calibration](../crates/portal-core/src/calibration/mod.rs) e no [adaptador CLI](../crates/portal-cli/src/calibration.rs).

O próximo trabalho de modelo é avaliar resíduos e sensibilidade em cenários sintéticos variados; só ampliar o modelo se houver erro que justifique a mudança. A etapa final será obter observações independentes, ajustar por condição e publicar o domínio validado junto da homologação no aparelho. Até lá, os resultados permanecem previsões do modelo efetivo.
