# Resultado: condições adversas e distância de disparo

Entrega Rust **0.2.0**, em 2026-10-16. Atmosfera, vento temporal, clima, sólidos e envelope de disparo foram implementados e verificados em software. Nenhuma execução desta entrega mede sensores, clima real ou desempenho no aparelho; essa etapa permanece no final.

Este registro preserva os 37 testes e 30 famílias MathML da versão 0.2.0. A entrega posterior de [fluidos visuais](resultado-fluidos.md), versão 0.3.0, acrescenta solver/renderização de partículas e novas verificações.

## Implementação entregue

| Área | Resultado |
|---|---|
| Atmosfera | Temperatura, pressão, umidade, densidade fixa ou mistura ideal calculada |
| Vento | Média e rajada senoidal prescrita, avaliadas no tempo de cada estágio RK4 |
| Clima/ambiente | Interno/externo, claro/chuva/neblina/neve, precipitação e visibilidade declaradas |
| Cena sólida | Chão, parede finita e até 32 caixas; distância ao primeiro sólido na mira |
| Contatos | Consulta compartilhada entre predição/simulação, refinamento por faces e identificação de obstáculos |
| Disparo | Envelope configurável antes da carga e imediatamente antes do consumo da dose |
| Diagnóstico | `conditions --at`, motivos de rejeição, snapshot ambiental e tempo de lançamento explícito em `predict` |
| HUD/exportação | Distância, temperatura, RH, vento, bloqueio; CSV ampliado para 20 colunas e replay com ambiente completo |
| Calibração | Timestamp absoluto por disparo obrigatório com rajadas; sem inferir atmosfera/vento desconhecidos |
| Documentação | Nove perfis sintéticos, manual, referências primárias e MathML 27–30 |

Consulte [contratos, comandos e limites](ambiente-e-disparo.md) e [correspondência dos cálculos](calculos-implementados.md). TOMLs anteriores preservam os padrões de compatibilidade; replays 0.1.0 são recusados pela mudança de versão e permanecem como evidência histórica.

## Verificações executadas

- **37 testes aprovados** em todo o workspace: os 29 anteriores, sete testes de condições adversas no núcleo e um workflow CLI que percorre os nove perfis.
- Formatação e Clippy com warnings como erro aprovados; [saída dos checks](pesquisa/checks-ambiente.txt).
- Quatro pacotes compilados em release, offline e com lockfile; [build](pesquisa/build-ambiente.txt).
- Rustdoc gerado com warnings como erro; [registro](pesquisa/rustdoc-ambiente.txt).
- Consultas `conditions` dos nove perfis executadas em release; [resumo](pesquisa/ambiente/summary.json).
- Simulações de 4 s para chuva/rajadas e alvo obstruído, com 960 ticks e 961 linhas de dados de 20 colunas cada; replays conferidos.
- PNGs do HUD renderizados e inspecionados, sem óptica e sem janela/GPU.
- MathML original/incorporado, XML, links locais e exemplos aritméticos verificados; [resultado documental](pesquisa/ambiente/docs-verification.json).

Os novos testes cobrem valor de referência e resposta da atmosfera; efeito da temperatura no tempo de impacto; fases da rajada; convergência temporal; concordância entre predição e simulação no mesmo lançamento; parede finita, chão, caixas e ausência de alvo; preservação dos recursos em bloqueios; nova conferência após a carga; timestamp de calibração e entradas inválidas. Há também um teste de caixa de 1 mm atravessada em um passo por um projétil de 1000 m/s e outro com obstáculo fora do raio de mira, mas dentro da trajetória curva.

O teste de caixa fina exigiu tratar a tolerância da raiz temporal separadamente da verificação de inclusão nas outras duas coordenadas da face. Assim, o arredondamento da coordenada normal do impacto não descarta uma interseção válida.

## Resultados dos perfis

As consultas registradas usam `t=0,3 s`; a distância é a do raio reto da mira. Os limites são provisórios e os cenários são sintéticos.

| Perfil | Primeiro sólido | Decisão |
|---|---|---|
| Chuva e rajadas | Parede a 4 m | Permitido |
| Interno | Parede a 4 m | Permitido |
| Calor | Parede a 4 m | Bloqueado: 50 °C fora do envelope |
| Neve | Parede a 4 m | Bloqueado: temperatura e neve |
| Neblina | Parede a 4 m | Bloqueado: visibilidade de 2 m |
| Vento forte | Parede a 4 m | Bloqueado: limite conservador de 20 m/s |
| Obstruído | Caixa a 2 m | Bloqueado: sólido antes da parede |
| Alvo distante | Parede a 50 m | Bloqueado: fora da faixa de 30 m |
| Sem sólido | Indisponível, `null` | Bloqueado: nenhum alvo |

No perfil de chuva/vento, `24 °C`, `100500 Pa` e `RH=0,85` produziram densidade de `1,167024793 kg/m³`. No instante consultado, o vento era aproximadamente `(7,80368; 0; −2) m/s`; o limite conservador do envelope era `9,60555 m/s`. O [diagnóstico](pesquisa/ambiente/rain-wind.json) previu impacto após `0,102562387 s` se lançado em `t=0,3 s`.

Na simulação com acionamento em `t=0`, o motor carregou e lançou em `t=2 s`, usando a fase correspondente. O tempo de voo foi `0,102522006 s`; após 4 s, o estado era `STABLE`, com uma dose consumida e aproximadamente 105 mL restantes. A diferença de tempo entre essa trajetória e a consulta em 0,3 s é esperada: os lançamentos usam fases distintas. [Resumo da execução](pesquisa/ambiente/rain-wind-run.json) e [replay](pesquisa/ambiente/rain-wind-replay.json).

No perfil obstruído, o motor permaneceu em `IDLE`, com zero disparos, volume inicial preservado e energia em zero. O bloqueio aconteceu antes da carga. [Execução](pesquisa/ambiente/blocked-run.json), [diagnóstico](pesquisa/ambiente/blocked.json) e [replay](pesquisa/ambiente/blocked-replay.json). Pequenas diferenças na última casa decimal do volume representam conversão numérica de unidades.

Os manifestos completos também foram preservados, com configuração resolvida e comandos: [chuva/rajadas](pesquisa/ambiente/rain-wind-manifest.json) e [obstrução](pesquisa/ambiente/blocked-manifest.json). Podem ser conferidos por `bash scripts/run.sh replay docs/pesquisa/ambiente/rain-wind-manifest.json` no motor 0.2.0.

![HUD estável com chuva e vento prescritos](imagens/ambiente-rain-wind.png)

![HUD com disparo bloqueado e primeiro sólido a 2 m](imagens/ambiente-blocked.png)

## Limites do resultado

O cálculo meteorológico é local e uniforme, com uma rajada conhecida de antemão. Não há consulta de clima ao vivo, estimativa de turbulência, interação do ar com obstáculos, hidrodinâmica da chuva ou lei térmica do fluido. Os perfis não validam transferência de uma calibração entre condições diferentes.

A geometria é declarada sólida no cenário; distância não é observação física. A colisão usa projétil pontual, parede e caixas fixas, sem malhas arbitrárias. Tangências/múltiplos cruzamentos num mesmo passo podem exigir passo menor. A política de disparo é uma regra configurável de simulação, sem certificação física dos limites.

O próximo refinamento depende de observar qual erro domina nas condições pretendidas. Os contratos já permitem preparar esses cenários e registrar seus resultados; calibração experimental e homologação no aparelho continuam na etapa final.
