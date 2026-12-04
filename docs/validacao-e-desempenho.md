# Validação numérica e desempenho

## Estado atual

Os critérios abaixo continuam como base de homologação. O [relatório Rust](resultado-implementacao.md) registra os testes e medições já executados; [checks-rust.txt](pesquisa/checks-rust.txt) contém o resultado dos checks. As metas Atom não foram medidas.

A [calibração offline](calibracao.md) tem critérios próprios e [evidências sintéticas](resultado-calibracao.md), incluindo disparos de validação separados, limites de erro, diagnóstico local do Jacobiano e comparação de passo. Medições e homologação no aparelho foram adiadas para a etapa final. A aprovação sintética não encerra a validação do modelo físico.

O [relatório do ambiente 0.2.0](resultado-ambiente.md) acrescenta testes de atmosfera, resolução temporal de rajadas, contatos com sólidos, distância e bloqueio de disparo com preservação dos recursos. Os 37 testes dessa versão e replays com rajadas verificam o software; não comprovam as faixas operacionais provisórias no aparelho.

O [relatório de fluidos 0.3.0](resultado-fluidos.md) atualiza o total para 43 testes, acrescentando compressão PBF, simetria simples, contatos, ciclo de vida, oclusão, limites do material e independência da frequência de desenho. Imagens e estatísticas de densidade complementam os testes, sem comprovar fidelidade hidrodinâmica ou tempo real no alvo.

## O que precisa ser demonstrado

Correção do código, adequação do modelo e velocidade são verificações distintas. Um benchmark não valida a física, e reproduzir uma equação não demonstra que o fluido real a segue.

| Nível | Evidência |
|---|---|
| Estrutura documental | Links locais existentes, XML bem formado, namespace e construção das equações |
| Código Rust | Testes de invariantes, estados e casos conhecidos |
| Método numérico | Solução analítica, convergência e residual |
| Modelo físico | Ensaio com dados independentes de calibração |
| Desempenho | Benchmark sustentado no Atom, com backend/driver identificados |

As tolerâncias abaixo são **critérios iniciais propostos**, não resultados já alcançados. Ajustá-las exige justificativa, registro e análise do impacto.

## Casos de referência

| Caso | Resultado/requisito |
|---|---|
| Queda do repouso, 1 s, sem arrasto | Deslocamento vertical −4,903325 m; velocidade −9,80665 m/s |
| Lançamento horizontal 40 m/s, 1 s, sem arrasto | Avanço 40 m; queda 4,903325 m |
| Dose 15 mL, 1200 kg/m³ | Massa 0,018 kg; raio esférico equivalente ≈15,30 mm |
| Reservatório 120 mL, doses 15 mL | 8 disparos completos; nono recusado; sem volume negativo |
| Carga ideal 5 MW por 2 s | Acréscimo 10 MJ, antes de saturar capacidade |
| Carga ideal 300 MJ partindo do zero a 5 MW | 60 s |
| Elipse de 1,90×0,90 m | Semieixos 0,95/0,45 m; área ≈1,343031 m² |
| Raio radial Ellis, `L=0` | `p` constante; atravessa garganta se inicialmente dirigido a ela |
| Raio crítico | Não classificar por exaustão de passos como um dos céus |
| Relógio | 60 s = 14400 ticks se `dt=1/240 s` |
| RGB565 320×240 a 30 FPS | 153600 bytes/frame; 4,608 MB/s de payload |
| RGBA8 320×240 | 307200 bytes/frame, aproximadamente 300 KiB |

## Critérios numéricos

- Queda livre/lançamento analítico: erro absoluto máximo inicial de `1e-8 m` e `1e-8 m/s` em cenários de até 2 s com `f64`. Se não passar, investigar fórmula/contagem de ticks antes de relaxar a tolerância.
- Arrasto: comparar passos `h`, `h/2`, `h/4` no mesmo tempo final, antes de colisão. Proposta: diferença de posição entre as duas resoluções mais finas abaixo de `1 mm`. Isso é erro numérico, não incerteza experimental.
- RK4: para solução suave no regime assintótico, diferenças consecutivas tendem a uma razão próxima de 16. Não exigir essa razão sob arredondamento dominante, funções não suaves ou eventos sem refinamento.
- Impacto: distância ao plano e alteração por refinamento temporal abaixo de `1 mm`; testar normal invertida, tangência e alta velocidade. Separar erro de integração do erro de localização do evento.
- Geodésicas: residual `abs(p²+L²/(l²+b²)−1) ≤ 1e-8` no conjunto CPU de referência não crítico. Perto do crítico, registrar custo/erro e classificar não resolvido quando não houver convergência.
- Corte distante: duplicar limite e comparar direção de saída; proposta inicial de diferença angular abaixo de `1e-5 rad` fora da região crítica.
- LUT/GPU: comparar direções, classificação e depois imagens; proposta inicial de erro angular `≤1e-3 rad` fora de uma faixa crítica explicitamente publicada. Nunca ocultar classificação errada com média de erro de cores.
- Repetição: mesma build/configuração/comandos deve preservar sequência de eventos e resultados dentro da tolerância escolhida. Entre CPU/GPU ou arquiteturas, medir divergência.

Os cálculos e as hipóteses estão no [catálogo MathML](matematica/README.md). Não usar igualdade de hashes de imagens como único teste de correção óptica.

## Metas propostas para o Atom

| Métrica | Meta inicial a homologar |
|---|---|
| HUD | 320×240 a 30 FPS, orçamento médio de 33,33 ms/frame |
| Apresentação | Registrar mediana, p95, p99 e frames perdidos; orçamento p95 proposto de 33,33 ms |
| Entrada → primeira resposta visual | p95 abaixo de 100 ms, medido de comando recebido à apresentação |
| Memória residente do processo | Até 256 MiB como orçamento inicial, com buffers/texturas limitados |
| Referência física | Sem ticks perdidos; atraso acumulado explicitamente registrado |
| Óptica | Frequência independente e qualidade adaptável, sem mínimo garantido antes da medição |
| Sessão sustentada | 15 min no gabinete/alimentação alvo, observando degradação térmica |

Essas metas não foram medidas. O orçamento do processo não inclui todo o SO nem toda alocação do driver; coletar também pressão total de memória. Reduzir FPS óptico não autoriza reduzir a atualização do HUD ou a precisão física sem decisão explícita.

## Protocolo de benchmark

1. Registrar revisão do código, toolchain, profile de build, SO/kernel, GPU, backend, driver, resolução e assets.
2. Usar build `release`; reservar medições de debug para diagnóstico.
3. Aquecer por 30 s; coletar no mínimo 60 s por cenário; repetir três vezes. Fazer sessão térmica separada de 15 min.
4. Cenários: HUD estático; ciclo sem óptica; óptica estática; câmera móvel; raio crítico; exportação; display real.
5. Medir separadamente update, ray tracing, composição, upload/readback, espera e apresentação. Tempo de API CPU não é necessariamente tempo GPU.
6. Registrar percentis, pior intervalo, uso de memória e frequência/temperatura quando os sensores estiverem disponíveis.
7. Comparar otimizações com mesmas entradas, tolerâncias e qualidade. Não chamar driver software de GPU acelerada.

## Orçamentos derivados

Com limite de 600 passos, 320×240 gera até 46.080.000 passos por imagem; a 30 FPS, 1.382.400.000 passos/s. É teto de trabalho, não benchmark: há término antecipado e cada passo pode envolver várias avaliações.

Dois buffers RGBA8 somam 614400 bytes; buffers de profundidade, tabelas, alinhamento, assets e alocação do driver são adicionais. Um minuto de RGB565 sem compressão a 30 FPS exige 276480000 bytes (≈263,67 MiB), inadequado para presumir armazenamento integral em RAM de um microcontrolador sem analisar seu modelo.

Um enlace UART 115200 baud em 8N1 transporta no máximo ideal 11520 bytes/s de payload. Um quadro RGB565 de 153600 bytes levaria pelo menos 13,33 s. Preferir eventos/HUD local ou enlace adequado, com medição. SPI de 40 Mbit/s é apenas exemplo de orçamento: 4,608 MB/s já utiliza 36,864 Mbit/s de payload; comandos e pausas consomem a margem restante.

## Verificação da documentação nesta entrega

Verificar XML/namespace/estrutura MathML, presença de uma pasta por cálculo, links relativos e exemplos aritméticos. Isso não é validação por XSD completo nem prova formal das equações. Na etapa inicial não havia workspace; após a implementação os testes Cargo foram executados, com resultados registrados no relatório acima.
