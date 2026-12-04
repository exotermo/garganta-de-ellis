# Resultado da entrega de calibração

Data: **2026-10-16**. Esta entrega implementa e verifica a calibração offline do modelo efetivo em Rust. As observações utilizadas são **sintéticas**; não houve medição, integração com sensores nem homologação no aparelho. Essa etapa física ficou para o final por decisão do projeto.

Registro histórico da versão 0.1.0: os 29 testes, 26 famílias MathML e hashes abaixo são dessa entrega. A versão 0.2.0 acrescenta [condições adversas](resultado-ambiente.md), mantendo esses artefatos históricos intactos.

## Entregue

- Importação JSON com schema, procedência, unidades, incerteza por posição e divisão por disparos completos.
- Ajuste limitado de velocidade e/ou arrasto, com mínimos quadrados ou perda de Huber, usando a balística compartilhada.
- Ajuste da dose média quando há volume observado suficiente; validação independente do volume.
- Erros antes/depois em ajuste e validação, resíduos por observação, diagnóstico local do Jacobiano e refinamento de passo.
- Candidata TOML e relatório, sem alteração da configuração ativa; preservação de saídas existentes e rejeição explícita de ajustes inadequados.
- Exemplo versionado, manual, fontes primárias, MathML 25/26 e atualização do README/plano de ação.

O contrato e os limites estão no [manual de calibração](calibracao.md). Implementação: [API do núcleo](../crates/portal-core/src/calibration/mod.rs), [solver](../crates/portal-core/src/calibration/solver.rs), [predição/dados](../crates/portal-core/src/calibration/data.rs) e [CLI](../crates/portal-cli/src/calibration.rs).

## Verificações executadas

| Verificação | Resultado e evidência |
|---|---|
| Formatação e Clippy com `-D warnings` | Passaram; [checks-calibracao.txt](pesquisa/checks-calibracao.txt) |
| Testes de todo o workspace, offline e com lockfile | **29 passaram:** 17 do motor original, 7 de calibração no núcleo, 3 do renderer e 2 workflows CLI |
| Build release de todo o workspace | Quatro pacotes compilados; [build-calibracao.txt](pesquisa/build-calibracao.txt) |
| Rustdoc sem dependências, warnings como erro | Gerado; [rustdoc-calibracao.txt](pesquisa/rustdoc-calibracao.txt) |
| CLI release: demo e importação do exemplo JSON | Aprovação sintética, com os mesmos parâmetros exportados |
| CLI release: perda de Huber | Aprovação sintética; neste conjunto sem erros extremos, resultado equivalente ao quadrático |
| Uso da candidata no comando `check` | Configuração válida; [candidate-check.json](pesquisa/calibracao/candidate-check.json) |
| Uso da candidata em `predict` e despacho por `scripts/run.sh` | Predição executada e ajuda da CLI conferida; [candidate-prediction.json](pesquisa/calibracao/candidate-prediction.json) e [cli-help.txt](pesquisa/calibracao/cli-help.txt) |
| MathML e documentação | 26 originais, cópias incorporadas no visualizador, estrutura XML, links locais e 12 exemplos aritméticos da calibração; [docs-verification.json](pesquisa/calibracao/docs-verification.json) |

Os sete testes do núcleo cobrem recuperação de parâmetros/volume, preservação da base, ausência de vazamento dos dados de validação, referência analítica independente sem arrasto, identificabilidade, limites de busca, observação extrema com Huber, dados inválidos, limite de iterações, passo não resolvido e validação independente de volume. O novo workflow CLI executa os binários, confere artefatos, relê a candidata, recalibra dados exportados, recusa sobrescrita e verifica relatório/código de saída de rejeição.

O teste de releitura inicialmente detectou diferenças nos últimos bits das observações JSON. A ativação de `serde_json/float_roundtrip` preservou os valores `f64`, e a recalibração passou a gerar a mesma candidata neste ambiente. Isso não estabelece identidade binária entre arquiteturas ou versões.

## Ensaio sintético reproduzível

```bash
bash scripts/cargo.sh build --locked --offline --release --workspace
target/release/portal-sim calibration-demo --output output/calibration/meu-ensaio
target/release/portal-sim calibrate --data calibration/examples/synthetic.json --output output/calibration/meu-ajuste
```

Use pastas novas. O ensaio registrado foi executado em `output/calibration/verified`. O gerador usa quatro disparos de ajuste e dois de validação, dez posições por disparo, RK4 com metade do passo base e perturbações determinísticas de até 1 mm por coordenada. A escala declarada de 2 mm é ilustrativa. Gerador e ajustador compartilham a mesma equação de movimento; esse exercício não testa adequação ao fluido real.

| Grandeza | Configuração base | Verdade sintética | Candidata |
|---|---|---|---|
| Velocidade, m/s | 40 | 46 | 46,00000722 |
| Arrasto efetivo `C_d` | 0,47 | 0,68 | 0,6800016524 |
| Dose, mL | 15 | 18 | 18 |
| RMSE espacial de ajuste, m | 0,73275233 | — | 0,00125045 |
| RMSE espacial de validação, m | 0,75763365 | — | 0,00122891 |

O otimizador convergiu em cinco iterações, com 79 avaliações e término `small_objective_change`. Condição local do Jacobiano: aproximadamente `55,76`; correlação das colunas: `−0,9676`. Nenhum parâmetro livre ficou no limite de busca. A correlação alta mostra que velocidade e arrasto ainda se compensam parcialmente; não extraímos intervalos de confiança desse diagnóstico.

A dose tem desvio padrão amostral de `0,02160247 mL` em quatro observações de ajuste. O RMSE de volume em duas observações de validação é `0,020 mL`. A maior diferença de posição entre previsões com `h` e `h/2` foi aproximadamente `4,71×10⁻¹¹ m`, limitada a este conjunto e regime. Esse valor descreve sensibilidade numérica ao passo, sem representar precisão física.

O relatório registra `acceptance_passed: true`, `experimental_calibration: false` e `data_origin: synthetic`. Os limites de aprovação são escolhas do projeto, descritas no manual.

O comando `predict` aceitou a candidata e previu impacto na parede virtual a 4 m. A covariância desse comando continua baseada em entradas assumidas de velocidade e mira; o fluxo de calibração não a substitui automaticamente por incertezas inferidas.

Evidências preservadas: [resumo e hashes das entradas](pesquisa/calibracao/summary.json), [relatório completo](pesquisa/calibracao/report.json), [resíduos CSV](pesquisa/calibracao/residuals.csv), [candidata](pesquisa/calibracao/candidate.toml) e [versão/ambiente da execução](pesquisa/calibracao/execution.json). Entradas: [observações sintéticas](../calibration/examples/synthetic.json) e [configuração verdadeira do gerador](../calibration/examples/synthetic-truth.toml).

## Limites e continuidade

Não há observações experimentais disponíveis. Os parâmetros ajustados, o RMSE e a aprovação acima só verificam o fluxo de software. A candidata sintética não foi promovida para `config/default.toml`.

O ajuste não identifica reologia, pressão, atraso de disparo, orientação desconhecida, fragmentação ou interação entre gotas. Incerteza temporal, correlação entre quadros e dispersão entre disparos não entram em uma covariância inferida nesta versão. Dados de condições distintas não devem ser combinados em um único ajuste global.

A continuidade segue o [plano atualizado](plano-de-acao.md): avaliar resíduos e sensibilidade do modelo em software; na etapa final, coletar observações reais independentes, calibrar por condição, publicar erro experimental e homologar sensores/display/desempenho no aparelho.
