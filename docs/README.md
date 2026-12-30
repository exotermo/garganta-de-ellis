# Documentação do portal-sim

**Comece pelo [livro no README](../README.md)**: instalação, uso, arquitetura, a matemática das 58 famílias, as decisões e a história do projeto. Esta página é o índice dos manuais detalhados. O repositório público é [exotermo/garganta-de-ellis](https://github.com/exotermo/garganta-de-ellis); as regras de colaboração estão em [CONTRIBUTING.md](../CONTRIBUTING.md) e as versões no [CHANGELOG](../CHANGELOG.md).

Pesquisa e planejamento revistos em **2026-10-18**. Fontes `latest` podem mudar; links versionados são preferidos para reproduzir decisões.

## Retomar em outra máquina

Comece pelo [contexto atual](CONTEXTO.md) e pelo [guia de transferência](TRANSFERENCIA.md). [AGENTS.md](../AGENTS.md) contém as orientações para a nova sessão do Codex. Código e documentos acompanham a pasta; histórico e autenticação do agente não fazem parte do pacote.

## Implementação disponível

O motor Rust está em quatro pacotes: núcleo físico, framebuffer/HUD, CLI e janela wgpu/winit. Comece pelo [manual do motor](motor-rust.md), pelo [relatório de execução](resultado-implementacao.md) e pela [correspondência MathML/código](calculos-implementados.md). A instalação local está em `.tools/`; nenhum runtime Python é necessário.

A [calibração offline](calibracao.md) está disponível, com [ensaio sintético e testes próprios](resultado-calibracao.md). Medições e homologação no aparelho foram adiadas para o final. As observações disponíveis são sintéticas e não estabelecem precisão experimental.

A versão **0.2.0** acrescentou [ambiente e condições de disparo](ambiente-e-disparo.md): atmosfera, rajadas, clima, visibilidade, sólidos e distância. Seu [relatório histórico](resultado-ambiente.md) registra 37 testes e ensaios dos nove perfis sintéticos.

A versão **0.3.0** acrescentou [fluido visual por partículas e superfície dielétrica](renderizacao-fluidos.md). O [relatório de fluidos](resultado-fluidos.md) registra seus ensaios e 43 testes históricos.

A versão **0.4.0** acrescentou [renderização GPU](renderizacao-gpu.md): superfície, material, portal crescendo, carga em conflito e HDR/bloom. O [relatório GPU](resultado-gpu.md) registra 44 testes automáticos e um teste gráfico explícito, além da sequência de quadros. Naquela entrega, o catálogo tinha **38 famílias MathML**; os relatórios anteriores preservam a evidência de cada versão.

A versão **0.5.0** acrescentou [fenda e distorção externa](fenda-espaco-tempo.md): potencial regularizado, desvio do fundo, corte estreito e profundidade aparente. O [resultado](resultado-fenda.md) registra 48 testes automáticos e dois gráficos explícitos. Naquela entrega, o catálogo tinha **40 famílias MathML**. A abertura é visual; a métrica de Ellis permanece estática.

A versão **0.6.0** acrescentou [destinos, fluido energizado e par de portais](navegacao-e-portais.md). O [resultado](resultado-rede.md) registra 55 testes automáticos, três gráficos, ciclo de 70 s e replay. Naquela entrega, o catálogo tinha **43 famílias MathML**. Coordenadas e transformações são calculadas; custos de energia e ligação do campo à distorção são hipóteses fictícias.

A versão **0.7.0** acrescentou [movimentação humana e travessia bidirecional](movimentacao-e-travessia.md). O [resultado](resultado-travessia.md) registra 63 testes automáticos, quatro gráficos e uma sequência de ida e volta com câmera GPU. O catálogo atual tem **46 famílias MathML**. A cápsula é um avatar cinemático configurável, sem validação biomecânica.

A versão **0.7.1** acrescentou [controles por toque para celular/RDP](controles-mobile.md), perfil vertical e alternativa ao código físico de teclado. Os testes de entrada e de alinhamento do painel elevam a suíte a 68 testes automáticos. A física e as 46 famílias MathML permanecem iguais.

A versão **0.7.2** trouxe [navegação de desktop pelo mouse](controles-mouse.md): caminhada por botão mantido, arrasto absoluto para olhar, roda para passos e clique do meio para disparar. A suíte passou a 72 testes automáticos; a física e as 46 famílias MathML permaneceram iguais. A **0.7.3** tornou as bocas unilaterais ([registro](pesquisa/unilateral-2026-10-18/README.md)).

A versão atual é **0.11.0**:

- [película com tensão de escoamento, quebra do jato e respingo](renderizacao-fluidos.md) (famílias 53 e 54);
- [portal em qualquer superfície e travessia pelo chão](movimentacao-e-travessia.md) (família 55);
- [som sintetizado](som.md) (família 56).

A **0.10.0** corrigiu o travamento do fluido na abertura e trouxe a película de molhamento e o portal ajustado perto das bordas ([registro](pesquisa/fluido-portal-borda-2026-12-29/README.md)).

A **0.9.1**: a página do [tecido do espaço-tempo](tecido-espaco-tempo.md) passou a incluir a Terra, que é a fonte dominante ([registro](pesquisa/terra-espaco-tempo-2026-10-19/README.md)). A 0.9.0 trouxe a página. Ela acompanha a simulação ao vivo e mostra o campo fraco das massas reais e a garganta de Ellis exigida pelas equações de Einstein ([família 50](matematica/50-tecido-espaco-tempo/README.md), [registro](pesquisa/tecido-espaco-tempo-2026-10-19/README.md)). Na 0.8.1, o [dispositivo na mão](dispositivo-mao.md) ganhou um modelo 3D de arma com empunhadura, corpo quadrado e tela no topo, que mostra a tela do cálculo da CLI, além da câmera de inspeção `I` ([registro](pesquisa/modelo-arma-2026-10-18/README.md)). A 0.8.0 trouxe o dispositivo: pose de pegada, tela de 300×300, telêmetro multizona, ajuste de tiro por Newton com nivelamento na saída, propulsão por CO₂ ou mola e comando `aim` na CLI. São 87 testes automáticos, 6 gráficos explícitos e **49 famílias MathML** ([registro](pesquisa/dispositivo-mao-2026-10-18/README.md)).

## Ordem de leitura

1. [Plano de ação](plano-de-acao.md).
2. [Hardware e drivers](hardware-e-drivers.md).
3. [Arquitetura](arquitetura.md) e [ADRs](decisoes/README.md).
4. [Modelos físicos](modelos-fisicos.md).
5. [Catálogo MathML](matematica/README.md) e [visualizador](matematica/index.xhtml).
6. [Validação e desempenho](validacao-e-desempenho.md).
7. [Fontes e evidências](pesquisa/fontes.md).
8. [Verificação desta documentação](pesquisa/validacao-documental.md).

## Estados de conhecimento

| Estado | Significado |
|---|---|
| Observado | Leitura ou comando nesta sessão, limitado ao ambiente acessível |
| Documentado | Informação de fonte primária; não equivale a teste no aparelho |
| Derivado | Resultado algébrico/numérico a partir de entradas explícitas |
| Decidido | Escolha de projeto, com alternativas possíveis |
| Proposto | Meta ou parâmetro sujeito a validação |
| Pendente | Depende de equipamento, medição ou implementação |

O relatório de implementação registra o que foi testado e medido no notebook. O fluxo de ajuste de parâmetros está implementado; calibração física do fluido e compatibilidade/desempenho no Atom continuam pendentes. A pesquisa e os critérios originais permanecem para orientar a homologação.

## Escopo desta entrega

Implementação Rust, documentação, inventário, decisões e especificação matemática. A configuração Python original foi preservada em `legado/`; seu esqueleto de execução foi substituído. MathML descreve as equações em marcação estruturada: não é código executável, prova formal ou um mecanismo automático de simulação.
