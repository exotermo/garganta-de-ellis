# Plano de ação para o motor Rust

## Ordem de trabalho atualizada em 2026-10-16

Por decisão do projeto, a medição e a homologação no aparelho ficam para a última etapa. A calibração offline, o ambiente e o fluido visual já estão implementados. A versão 0.5.0 acrescenta distorção externa e abertura de fenda à composição GPU. Os entregáveis de calibração e a etapa experimental permanecem:

1. **Disponível:** contrato JSON com procedência e separação de disparos de ajuste/validação; exemplo sintético identificado.
2. **Disponível:** ajuste Rust de velocidade/arrasto e volume médio, perda quadrática/Huber, limites e diagnóstico de identificabilidade.
3. **Disponível:** relatório antes/depois, resíduos, verificação de passo e candidata exportada sem alterar a configuração ativa; [manual](calibracao.md) e [resultados](resultado-calibracao.md).
4. **Próxima evolução:** ampliar casos sintéticos e examinar resíduos/sensibilidade para definir quais limites do modelo precisam de melhoria. Manter observações finais independentes quando houver dados experimentais.
5. **Etapa final:** coletar observações reais, calibrar por condição e medir erro experimental; integrar sensores e homologar display, backend, desempenho e recursos no aparelho.

A numeração P0–P8 abaixo identifica frentes de trabalho e suas dependências, sem obrigar uma sequência linear. A parte offline de P8 avança agora; dependências físicas continuam abertas. Testes sintéticos não encerram o aceite experimental.

## Progresso da implementação Rust

| Etapa | Situação nesta entrega |
|---|---|
| P0 | Inventário do notebook disponível; Atom/display/sensores ainda pendentes |
| P1 | Workspace, toolchain exata, configuração e CLI implementados |
| P2 | Ciclo, recursos, comandos, eventos e relógio implementados e testados |
| P3 | Balística, impacto refinado e incerteza local implementados e testados |
| P4 | Grafo GPU de superfície, material, portal/HDR e diagnóstico offscreen implementados; homologação de janela/Atom pendente |
| P5 | HUD, trajetória, controles e exportação implementados; ensaio físico pendente |
| P6 | Referência de Ellis e cache por pixel implementados; limites de validação no relatório |
| P7 | Cache e benchmark local disponíveis; LUT radial, perfil térmico e metas Atom pendentes |
| P8 | Calibração offline implementada e verificada com dados sintéticos; ToF/helper disponível; calibração experimental e integração física pendentes |

Veja [manual](motor-rust.md), [mapeamento dos cálculos](calculos-implementados.md) e [evidências](resultado-implementacao.md). As etapas abaixo preservam os critérios do plano, incluindo itens ainda não homologados.

## Objetivo

Calcular a trajetória de uma dose de fluido, detectar impacto em geometria conhecida, administrar recursos fictícios e apresentar óptica de Ellis e HUD independente. O núcleo executará sem GPU. A integração física preservará contratos de estado/eventos, com adaptadores e firmware próprios quando necessários.

Rust está decidido e `wgpu`/`winit` estão implementados. As versões estão fixadas no lockfile; compatibilidade do backend e desempenho no aparelho ainda precisam de experimentos. A base das decisões está em [fontes](pesquisa/fontes.md), [hardware](hardware-e-drivers.md) e [ADRs](decisoes/README.md).

## P0 — Identificar o alvo e fechar requisitos

**Dependências:** nenhuma para iniciar documentação/núcleo; acesso ao Atom para homologar o alvo.

- Identificar placa, SKU, RAM, armazenamento, SO, arquitetura de usuário e firmware de boot. Não deduzir o modelo pelo anúncio de venda.
- Coletar relatórios distintos do notebook e do Atom, seguindo o diagnóstico documentado.
- Identificar display/controlador, resolução, profundidade de cor, barramento, frequência e caminho de acesso pelo SO.
- Identificar sensores de distância/orientação/pressão, latência, unidades, timestamps e validade.
- Adotar inicialmente uma parede virtual plana com posição e normal conhecidas, sem sensores reais.
- Definir 60 s como duração máxima em tempo simulado. Pausa congela o cenário; timeout de comunicação física usa tempo monotônico separado.
- Separar parâmetros da máscara elíptica, garganta esférica e destino fictício.

**Entrega:** inventário do alvo, requisitos e pendências físicas.

**Aceite:** CPU/SO sustentados por evidência; backend não declarado compatível apenas por existir um pacote instalado. Sem Atom, P1–P3 avançam, mas P4 não fecha no alvo.

## P1 — Preparar Rust e workspace mínimo

**Dependências:** requisitos do núcleo identificados.

- Preparar Rust pelo canal oficial; registrar `rustc -Vv`/`cargo -V`; fixar versão exata em `rust-toolchain.toml` após compilação real.
- Criar `portal-core` e `portal-cli`. Abrir os pacotes gráficos quando houver código para eles.
- Fixar edition, `rust-version`, dependências e `Cargo.lock`. Começar pela biblioteca padrão; avaliar `serde`/`toml` para configuração.
- Validar configuração: unidades, valores finitos, intervalos, recursos não negativos e relações entre parâmetros.
- Identificar parâmetros como reais convencionais, medidos, hipotéticos ou fictícios.
- Executar CLI equivalente ao ponto de entrada antigo; depois substituir `scripts/run.sh` e remover os artefatos Python de execução.
- Estabelecer checks `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` quando existirem pacotes.

**Entrega:** binário de terminal com configuração validada.

**Aceite:** compilação/testes reais, toolchain fixada e execução sem GPU. Não apresentar comandos Cargo como funcionais antes dessa etapa.

## P2 — Domínio, relógio e recursos

**Dependências:** P1; cálculos MathML 10–13 e 19/24.

- Tipos distintos para comprimento, energia, volume, tempo e destino; unidades SI e referencial documentado.
- Máquina de estados com avanço explícito por tick e sem acesso direto ao relógio de parede.
- Definir energia inicial, capacidade, limiar de disparo, custo de abertura e potência de dreno. Carga resulta da potência integrada.
- Consumo de fluido uma única vez por disparo aceito. Recusar comandos incompatíveis com estado/recursos.
- Eventos com tick e sequência; registrar comandos, configuração e seed para replay.
- Proposta inicial: tick de 1/240 s, sujeito à convergência. Limitar trabalho por iteração da UI, registrar atraso e preservar ticks pendentes, sem aumentar silenciosamente o passo.

**Entrega:** ciclo completo no terminal com impacto sintético controlado.

**Aceite:** contabilidade coerente de energia/volume, nenhum consumo duplicado, duração com erro máximo de um tick. Replays comparados por tolerâncias, sem prometer igualdade binária entre arquiteturas.

## P3 — Balística validada

**Dependências:** P2; cálculos 01–09 e 22–23.

- Projétil pontual com massa/área efetivas, gravidade uniforme e ar parado; adicionar vento por velocidade relativa.
- Derivada posição/velocidade e RK4 em `f64`, sem dependências gráficas.
- Comparar queda livre/lançamento sem arrasto com solução analítica; verificar convergência com arrasto.
- Detectar cruzamento do plano entre amostras; refinar instante de impacto em trajetórias curvas.
- Tratar tangência, voo expirado, ausência de alvo, origem na parede e entradas inválidas.
- Registrar hipóteses de massa, área e coeficiente de arrasto. Manter reologia isolada, sem converter viscosidade em correção arbitrária de `C_d`.
- Usar pressão ideal somente como estimativa inicial; medir velocidade real antes de alegar predição experimental.

**Entrega:** CSV de trajetória, impacto, tempo de voo e recursos.

**Aceite:** critérios de [validação](validacao-e-desempenho.md) satisfeitos, com modelo e ausência de calibração identificados.

## P4 — Experimento gráfico e escolha do backend

**Dependências:** P1 para desenvolver; P0 para homologar no Atom. Pode avançar enquanto P2/P3 são implementados.

- Janela `winit`; enumeração `wgpu` com GPU/backend/driver/features/limites/capacidades da superfície.
- Testar Vulkan e GLES separadamente quando disponíveis. Pedir somente recursos usados pelo perfil básico.
- Desenhar textura 320×240 preservando 4:3; não exigir compute, storage textures ou ray tracing experimental.
- Tratar minimização, tamanho zero, redimensionamento, perda de superfície e ausência de adaptador.
- Se não atender ao Atom, experimentar OpenGL/GLES direto em Rust ou framebuffer CPU; registrar evidência antes de adotar outro caminho.

**Entrega:** relatório e ADR com versões exatas, backend preferido e alternativa testada.

**Aceite:** imagem correta em sessão sustentada no Atom e capacidades suficientes. Driver por software serve a teste funcional, não comprova aceleração.

## P5 — Primeira versão visual completa

**Dependências:** P3/P4.

- Visualização de inspeção com parede, trajetória e impacto; HUD em alvo de renderização independente.
- HUD com estado, destino configurado, fluido, energia e duração máxima de 60 s.
- Máscara elíptica, abertura e colapso como efeitos fictícios, separados da óptica.
- Sensor indisponível aparece como indisponível; nunca como distância zero válida.
- Exportar quadros e metadados, sem leitura síncrona da GPU a cada frame no caminho normal de apresentação.

**Entrega:** gatilho → trajetória → impacto → abertura → estabilidade → colapso.

**Aceite:** fluxo observável e repetível; alterar FPS da janela não modifica o resultado do replay físico.

## P6 — Óptica de referência

**Dependências:** P3; cálculos 14–17 e convenção artística documentada.

- Métrica estática de Ellis, câmera local e plano orbital de cada raio.
- Integração com normalização, invariantes e casos radiais; separar transmitido/refletido/não resolvido.
- Texturas numeradas para validar identificação e orientação dos céus.
- Comparar passos e limites distantes; duplicar o limite de parada para estimar truncamento.
- Produzir pequenas imagens offline antes de exigir tempo real.

**Entrega:** renderer CPU de referência com imagens, parâmetros e relatório numérico.

**Aceite:** invariantes e casos conhecidos passam; não afirmar equivalência exata à métrica Dneg de Interstellar.

## P7 — Otimização por medição

**Dependências:** P5/P6 e Atom disponível para fechar metas.

- Medir CPU por subsistema, apresentação, memória residente, latência de entrada e GPU quando suportado.
- Comparar integração por raio, mapas de consulta e resoluções internas menores com as mesmas entradas.
- Usar simetria esférica com tabelas normalizadas; manter chaves de cache e critérios de invalidação explícitos.
- Refinar perto do parâmetro crítico; não interpolar entre regiões de céus diferentes.
- WGSL para composição/amostragem; compute opcional somente nos perfis que o suportem.
- Adicionar paralelismo somente após profiling. Não começar por múltiplas threads sem necessidade.
- Degradação explícita: manter HUD, reduzir resolução/frequência óptica e usar cache. Não reduzir precisão física silenciosamente.

**Entrega:** comparação de custo, qualidade e erro com a referência preservada.

**Aceite:** metas propostas medidas no alvo; otimização dentro da tolerância; justificativa para metas não atingidas.

## P8 — Calibração e prop físico

**Dependências:** P3 para o fluxo offline. Componentes identificados e medições reais para a integração física final.

O fluxo offline está implementado: ver [calibração](calibracao.md), [MathML 25](matematica/25-ajuste-parametros/README.md) e [26](matematica/26-validacao-calibracao/README.md). A execução sintética comprova o funcionamento do ajuste, sem encerrar os itens experimentais abaixo.

- Protocolo versionado de snapshots/eventos com sequência, timestamp, unidades, validade e limites de mensagem.
- Calibrar sensor/bico e orientação. Uma distância pontual não certifica um plano de 1,90×0,90 m.
- Medir volume, velocidade e trajetórias; separar dados de ajuste e validação.
- Publicar erro de impacto, dispersão, viés e intervalo de condições em que o modelo foi validado.
- Escolher HUD local versus quadros conforme orçamento real do barramento.
- ESP32 e Zero 2 W têm integração própria; não presumir execução do renderer desktop.

**Entrega:** adaptador físico e relatório de calibração.

**Aceite:** recuperação de conexão, throughput medido e erro experimental informado. Sem ensaios, o resultado permanece previsão do modelo simplificado.

## Riscos e respostas

| Pendência/evidência | Resposta |
|---|---|
| Atom ainda não inspecionado | Avançar no núcleo; adiar fechamento gráfico do alvo |
| Display desconhecido | Não escolher protocolo/frequência por suposição |
| Zero 2 W anuncia GLES 2.0 | Caminho próprio de HUD/reprodução, fora do perfil GLES 3.0 de `wgpu` |
| Fluido sem medições | Parâmetros efetivos e erro experimental desconhecido |
| Raios críticos custosos | Refinamento/cache e classificação de não resolvido |
| Rust novo para o desenvolvedor | Aprender por CLI, tipos e testes antes de concorrência complexa |

## Continuidade

A versão 0.6.0 inicia [navegação, energia do fluido e par de portais](navegacao-e-portais.md), com coordenadas, poses, orçamento fictício, ledger e visão da saída. O [resultado](resultado-rede.md) registra ciclo e replay. A criação física de um túnel e seu custo real não são resultados desta simulação.

A versão 0.5.0 acrescenta [campo de distorção e fenda](fenda-espaco-tempo.md), com gradiente analítico, suporte compacto, preservação do primeiro plano e abertura estreita. O [relatório](resultado-fenda.md) documenta os ensaios. A formação real do espaço-tempo não é simulada; a óptica de Ellis segue estática.

A versão 0.4.0 implementa [renderização GPU](renderizacao-gpu.md): profundidade/espessura por instâncias, reconstrução da superfície, material, portal crescente, carga com fluxos opostos e HDR/bloom. O [relatório GPU](resultado-gpu.md) registra testes e imagens. Essa migração usa rasterização e fragment shaders; o solver PBF permanece na CPU. Compute e otimização adicional dependem de profiling, sem antecipar desempenho no aparelho.

A versão 0.3.0 acrescentou [partículas e fluido visual](renderizacao-fluidos.md), com superfície contínua, material, câmera lenta e bancada de inspeção. Seu [relatório](resultado-fluidos.md) preserva a verificação histórica CPU.

A versão 0.2.0 implementou [condições adversas e distância para disparo](ambiente-e-disparo.md): atmosfera calculada opcionalmente, rajadas, nove perfis, obstáculos sólidos, diagnóstico e envelope antes da carga/lançamento. O [relatório](resultado-ambiente.md) registra a verificação em software. Continua pendente validar parâmetros e limites com observações reais, mantendo a medição no aparelho para a última etapa.

Use a ordem atualizada no início deste documento. Workspace, ciclo, balística, HUD e exportação já estão disponíveis; a entrega de calibração acrescenta uma demonstração reproduzível sem exigir o aparelho. A conclusão física depende da disponibilidade dos componentes e das observações reais.

## Continuidade 0.7.0 — Movimento e passagem corporal

Implementados [corpo cinemático, câmera em primeira pessoa e travessia de ida e volta](movimentacao-e-travessia.md), com folga para cabeça/ombros, agachamento e bloqueio de saída obstruída. A GPU consulta o cenário compartilhado nos dois sentidos. O [resultado](resultado-travessia.md) registra testes e demonstração sem janela. Bocas horizontais, corpo articulado, escadas/rampas, importação da trilha de movimento e validação interativa permanecem fora desta entrega. Medições no aparelho continuam para o final.
