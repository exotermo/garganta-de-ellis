# Catálogo de cálculos em MathML

Cada cálculo possui uma pasta própria com `equacoes.mml` (MathML de apresentação estruturado) e `README.md` (símbolos, unidades, hipóteses, derivação, exemplo e verificação). Esta é a especificação matemática inicial; cálculos novos precisam de sua própria entrada antes da implementação.

Abra [index.xhtml](index.xhtml) em um navegador com suporte a MathML para visualizar todas as equações. O documento incorpora o MathML, funciona sem JavaScript/CDN e mantém links para cada original. Plataformas que não renderizam MathML no Markdown ainda podem abrir o XHTML ou ler a representação textual dos READMEs.

## Organização

| Pasta | Cálculo | Categoria |
|---|---|---|
| [01-gravidade-uniforme](01-gravidade-uniforme/README.md) | Gravidade uniforme | Física conhecida com campo local simplificado |
| [02-gravidade-newtoniana](02-gravidade-newtoniana/README.md) | Gravidade central e altitude | Modelo esférico newtoniano |
| [03-volume-massa-gota](03-volume-massa-gota/README.md) | Volume, massa e esfera equivalente | Geometria e modelo efetivo |
| [04-velocidade-saida-pressao](04-velocidade-saida-pressao/README.md) | Velocidade e vazão ideais de saída | Bernoulli ideal; estimativa a calibrar |
| [05-arrasto](05-arrasto/README.md) | Arrasto e aceleração resultante | Modelo aerodinâmico efetivo |
| [06-balistica-rk4](06-balistica-rk4/README.md) | Integração acoplada por RK4 | Método numérico explícito |
| [07-queda-livre-referencia](07-queda-livre-referencia/README.md) | Solução analítica sem arrasto | Referência exata do modelo uniforme |
| [08-impacto-plano](08-impacto-plano/README.md) | Impacto no plano entre amostras | Geometria e aproximação de evento |
| [09-reologia-lei-potencia](09-reologia-lei-potencia/README.md) | Viscosidade aparente por lei de potência | Modelo constitutivo empírico |
| [10-consumo-fluido](10-consumo-fluido/README.md) | Dose e autonomia do reservatório | Contabilidade de volume |
| [11-carga-capacitor](11-carga-capacitor/README.md) | Carga e tempo até o limiar | Balanço físico aplicado a fonte fictícia |
| [12-dreno-estabilidade](12-dreno-estabilidade/README.md) | Dreno, encerramento e indicador | Balanço de energia e regra fictícia |
| [13-geometria-elipse](13-geometria-elipse/README.md) | Máscara e área da elipse | Geometria da abertura artística |
| [14-metrica-ellis](14-metrica-ellis/README.md) | Métrica estática de Ellis | Geometria relativística hipotética |
| [15-geodesicas-nulas](15-geodesicas-nulas/README.md) | Geodésicas nulas normalizadas | Derivação da métrica de Ellis |
| [16-camera-raios](16-camera-raios/README.md) | Câmera e condições iniciais dos raios | Projeção geométrica e base local |
| [17-mapa-deflexao](17-mapa-deflexao/README.md) | Mapa de consulta da óptica | Aproximação numérica a validar |
| [18-escala-energia-teorica](18-escala-energia-teorica/README.md) | Escala dimensional de energia | Análise dimensional; não custo físico de portal |
| [19-relogio-passo-fixo](19-relogio-passo-fixo/README.md) | Acumulador, ticks e interpolação | Controle numérico de tempo |
| [20-orcamento-renderizacao](20-orcamento-renderizacao/README.md) | Orçamento de pixels e integração | Contabilidade de trabalho/memória |
| [21-transmissao-display](21-transmissao-display/README.md) | Transmissão e armazenamento de quadros | Orçamento de comunicação |
| [22-distancia-sensor](22-distancia-sensor/README.md) | Distância ToF e ponto amostrado | Princípio ideal e transformação geométrica |
| [23-incerteza-impacto](23-incerteza-impacto/README.md) | Incerteza de saída e sensibilidade | Aproximação linear e cálculo numérico |
| [24-temporizadores-animacao](24-temporizadores-animacao/README.md) | Temporizadores, abertura e colapso | Regra de estado e animação fictícia |
| [25-ajuste-parametros](25-ajuste-parametros/README.md) | Ajuste ponderado, Huber e Levenberg–Marquardt | Estimação numérica de parâmetros efetivos |
| [26-validacao-calibracao](26-validacao-calibracao/README.md) | Volume, resíduos e identificabilidade | Estatística descritiva e diagnóstico local |
| [27-atmosfera-umida](27-atmosfera-umida/README.md) | Atmosfera e densidade do ar úmido | Gases ideais e aproximação de saturação |
| [28-vento-rajadas](28-vento-rajadas/README.md) | Vento variável e tempo de integração | Campo prescrito e método numérico |
| [29-distancia-solidos](29-distancia-solidos/README.md) | Distância ao primeiro sólido conhecido | Geometria virtual e contato refinado |
| [30-condicoes-disparo](30-condicoes-disparo/README.md) | Envelope de condições para disparo | Regras provisórias do projeto |
| [31-particulas-kernels](31-particulas-kernels/README.md) | Partículas, vizinhança e densidade | Discretização visual e kernels SPH |
| [32-fluido-pbf](32-fluido-pbf/README.md) | Restrições e viscosidade visual | Solver PBF adaptado, sem calibração hidrodinâmica |
| [33-superficie-fluido](33-superficie-fluido/README.md) | Profundidade e reconstrução de superfície | Aproximação visual em espaço de imagem |
| [34-optica-fluido](34-optica-fluido/README.md) | Reflexão, refração e absorção | Material dielétrico e composição aproximada |
| [35-rasterizacao-gpu](35-rasterizacao-gpu/README.md) | Profundidade e espessura GPU | Renderização GPU / composição artística |
| [36-portal-dinamico](36-portal-dinamico/README.md) | Crescimento, ondas e borda do portal | Renderização GPU / composição artística |
| [37-carga-conflito](37-carga-conflito/README.md) | Fluxos opostos e interferência visual na carga | Renderização GPU / composição artística |
| [38-composicao-hdr](38-composicao-hdr/README.md) | Bloom, compressão tonal e composição sRGB | Renderização GPU / composição artística |
| [39-campo-distorcao](39-campo-distorcao/README.md) | Potencial compacto e desvio visual dos raios | Campo visual artístico / GPU |
| [40-abertura-fenda](40-abertura-fenda/README.md) | Ruptura estreita e profundidade aparente | Campo visual artístico / GPU |
| [41-navegacao-geodesica](41-navegacao-geodesica/README.md) | Coordenadas WGS84 e separação entre âncoras | Geodesia do elipsoide e mudança de coordenadas |
| [42-par-portais](42-par-portais/README.md) | Transformação entre entrada e saída | Geometria rígida e identificação escolhida |
| [43-energia-campo](43-energia-campo/README.md) | Orçamento, fases opostas e energia no fluido | Política energética fictícia e contabilidade |
| [44-corpo-humano](44-corpo-humano/README.md) | Cápsula, contatos e contenção na elipse | Geometria conservadora e avatar configurável |
| [45-locomocao](45-locomocao/README.md) | Locomoção e câmera humana | Controle cinemático em passo fixo |
| [46-travessia-corporal](46-travessia-corporal/README.md) | Cruzamento e velocidade transportada | Identificação fictícia de coordenadas |
| [47-propulsao-co2](47-propulsao-co2/README.md) | Propulsão por CO₂ regulado | Termodinâmica e Bernoulli simplificados; não calibrado |
| [48-propulsao-mola](48-propulsao-mola/README.md) | Propulsão por mola e pistão | Lei de Hooke com eficiência configurada |
| [49-dispositivo-mao](49-dispositivo-mao/README.md) | Pose na mão, telêmetro, ajuste de tiro e navegação | Geometria, método de Newton e regra de projeto |
| [50-tecido-espaco-tempo](50-tecido-espaco-tempo/README.md) | Campo fraco das massas, relógios e garganta de Ellis com densidade de energia exigida | Relatividade geral linearizada e equações de Einstein; garganta hipotética |
| [51-pelicula-molhamento](51-pelicula-molhamento/README.md) | Película, molhamento, drenagem e escurecimento da superfície | Modelo visual com leis conhecidas e reologia não calibrada |
| [52-ancoragem-borda](52-ancoragem-borda/README.md) | Abertura ancorada na marca perto das bordas | Regra de projeto (hipótese) |
| [53-jato-respingo](53-jato-respingo/README.md) | Fragmentação do jato, respingo e mancha no impacto | Correlações conhecidas com reologia não calibrada; visual |
| [54-pelicula-escoamento](54-pelicula-escoamento/README.md) | Película com tensão de escoamento e absorção pela abertura | Modelo visual de Herschel–Bulkley e regra de projeto |
| [55-portal-superficies](55-portal-superficies/README.md) | Portal em qualquer superfície e travessia pelo chão | Regra de projeto |
| [56-som-sintetizado](56-som-sintetizado/README.md) | Som sintetizado e espacialização | Acústica (forma) e síntese artística |
| [57-portal-moldado](57-portal-moldado/README.md) | Portal moldado ao terreno e travessia por qualquer face | Regra de projeto |
| [58-optica-liquida](58-optica-liquida/README.md) | Óptica da boca líquida: película fina, ondas e lente de Ellis | Física conhecida sobre hipótese |

## Formato e convenções

Usamos o namespace `http://www.w3.org/1998/Math/MathML` e elementos de apresentação como `mfrac`, `msup`, `msub`, `mroot` e `mtable`, com anotação textual de apoio. Não são imagens nem equações completas escondidas em `mtext`. Referência: [W3C MathML Core, snapshot 2025-06-24](https://www.w3.org/TR/2025/CR-mathml-core-20250624/).

SI é a convenção do núcleo. Vírgula decimal aparece na prosa; o MathML usa ponto decimal. Vetores têm seta. Os símbolos são locais à pasta: `h` pode ser altitude ou passo; `s` pode representar intervalo ou parâmetro; `b` é garganta, enquanto `b_e` é semieixo artístico. Consulte as tabelas antes de combinar modelos.

O catálogo mistura leis físicas, derivações, métodos numéricos e regras fictícias deliberadamente identificadas. A forma de apresentação não é um sistema de álgebra computacional ou prova formal; não executar MathML como solver.

## Manutenção

Ao alterar uma equação, atualizar original, representação textual, exemplo e cópia incorporada em `index.xhtml`. Verificar XML/namespace/estrutura, links e contas de referência. Validação estrutural não prova correção física. Os testes executados estão no [relatório Rust](../resultado-implementacao.md), e a correspondência está em [cálculos implementados](../calculos-implementados.md).

Veja [modelos físicos](../modelos-fisicos.md), [fontes](../pesquisa/fontes.md) e [critérios de validação](../validacao-e-desempenho.md).
