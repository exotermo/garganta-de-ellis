# Modelos físicos, hipóteses e predição

## Implementação

O núcleo numérico e a visualização estão implementados em Rust. Consulte [cálculos implementados](calculos-implementados.md) e [resultados dos testes](resultado-implementacao.md) para separar helpers, modelos executados e integração física ainda pendente. As hipóteses abaixo continuam válidas após a implementação.

## Classificação

| Categoria | Significado no projeto |
|---|---|
| Física conhecida | Equações aplicáveis dentro de hipóteses explícitas |
| Modelo efetivo | Parâmetros representam efeitos não resolvidos; exige calibração |
| Geometria hipotética | Solução matemática usada para óptica, sem demonstração de realização física |
| Regra fictícia | Comportamento do aparelho escolhido pelo projeto |
| Cálculo de engenharia | Contabilidade, geometria, erro numérico e orçamento de recursos |

Todos os cálculos estão no [catálogo MathML](matematica/README.md). Rust melhora controle de execução; não aumenta sozinho a fidelidade do modelo.

## Constantes e parâmetros

| Símbolo | Valor inicial | Natureza |
|---|---|---|
| `g_n` | 9,80665 m/s² | Gravidade padrão convencional exata, não medida local |
| `c` | 299792458 m/s | Velocidade da luz no vácuo, exata no SI |
| `G` | 6,67430×10⁻¹¹ m³ kg⁻¹ s⁻² | CODATA 2022; incerteza padrão 0,00015×10⁻¹¹ |
| `M_earth`, `R_earth` | 5,9722×10²⁴ kg; 6,371×10⁶ m | Aproximações preservadas da configuração; não constantes exatas nem modelo geodésico |
| `rho_air` | 1,225 kg/m³ | Condição nominal escolhida, não medição do ambiente |
| `rho_fluid`, `C_d`, velocidade | 1200 kg/m³; 0,47; 40 m/s | Hipóteses legadas não calibradas |
| `K`, `n` | 0,8 Pa·sⁿ; 1,6 | Hipóteses constitutivas não medidas |

Fontes para as constantes: [tabela NIST/CODATA](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) e [gravidade padrão](https://physics.nist.gov/cgi-bin/cuu/Value?gn%7Csearch_for=acceleration+gravity). Os valores de Terra aproximados fornecem `GM/R² ≈ 9,8203 m/s²`, diferente de `g_n`; não impor igualdade entre modos.

## Gravidade e balística

Primeiro modelo: campo uniforme local, corpo pontual de massa constante, arrasto quadrático e vento opcional. A força de arrasto usa velocidade **relativa ao ar** e sinal oposto a ela. `C_d` e área devem usar a mesma convenção; não adicionar o módulo duas vezes. [NASA: drag equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/)

O modelo não resolve geometria livre do líquido, evaporação, fragmentação, coalescência ou interação hidrodinâmica entre gotas. Uma esfera equivalente a 15 mL teria raio aproximado de 15,30 mm e massa de 18 g com a densidade legada. Isso evidencia a simplificação de tratar toda a dose como uma gota.

A literatura experimental de gotas discute deformação e ruptura; o comportamento precisa ser medido antes de substituir parâmetros efetivos por uma alegação de realismo. [Relatório NASA](https://ntrs.nasa.gov/api/citations/20110006379/downloads/20110006379.pdf)

A gravidade central fica disponível para comparação de altitude, mas é desnecessária para justificar um cenário local de poucos metros. Usar gravidade mais detalhada sem corrigir o erro dominante do fluido não garante melhor impacto previsto.

## Pressão e saída

A aproximação de Bernoulli fornece `v_ideal = sqrt(2 Δp/rho)` para reservatório ideal de grande seção, mesma altitude e perdas desprezadas. É um limite/modelo inicial, não uma descrição completa da descarga pneumática com gás compressível, válvula, bico e fluido não newtoniano. A vazão e o coeficiente de descarga exigem calibração. [NASA: Bernoulli](https://www.grc.nasa.gov/www/k-12/airplane/bern.html)

Exemplo derivado: 1200 kg/m³ e 40 m/s correspondem idealmente a 960000 Pa de pressão diferencial. Não é uma pressão real medida nem especificação de hardware.

## Reologia

Adotar a forma dimensional `mu_app = K gamma_dot^(n−1)`, com `K` em Pa·sⁿ. A forma com viscosidade em uma taxa de referência usa outro parâmetro: `mu_ref = K gamma_ref^(n−1)`. Não confundir os dois valores.

Para `n > 1`, o modelo representa aumento de viscosidade com cisalhamento. Ele não prova solidificação, estabilização de portal ou ausência de respingos. Faixa de cisalhamento, temperatura e limites da lei devem vir do ensaio. Regularizar os extremos é uma decisão numérica a documentar. [COMSOL: modelos não newtonianos](https://doc.comsol.com/6.4/doc/com.comsol.help.cfd/cfd_ug_fluidflow_single.06.085.html)

## Integração e impacto

RK4 clássico aproxima o estado acoplado posição/velocidade. Não é incondicionalmente estável; passo fixo exige teste de convergência. Tratar eventos de colisão separadamente. [Implementação e discussão por Glenn Fiedler](https://gafferongames.com/post/integration_basics/)

O cruzamento segmento/plano aproxima o trecho curvo entre ticks. Refinar por subpassos ou busca do zero da distância assinada e verificar o erro temporal/espacial. Uma parede virtual fornece normal/posição; um sensor de distância pontual não fornece uma parede completa.

## Óptica de Ellis

Usar a métrica estática com raio areal `r(l)=sqrt(l²+b²)`. A garganta em `l=0` é esférica e conecta duas regiões assintóticas. Escolher textura de céu para cada lado. A imagem elíptica numa parede é uma máscara artística/composição separada, não solução relativística derivada dessa geometria.

O artigo de James e colaboradores apresenta Ellis e a geometria Dneg ajustável usada em Interstellar. Não são a mesma métrica. [Artigo primário](https://arxiv.org/html/1502.03809v1)

Derivação adotada neste projeto: no plano equatorial, com parâmetro espacial afim `s` em metros e energia normalizada a 1, conservar `p² + L²/(l²+b²)=1`. Então `dl/ds=p`, `dp/ds=l L²/(l²+b²)²` e `dphi/ds=L/(l²+b²)`. A dedução pelo lagrangiano está na pasta [geodésicas](matematica/15-geodesicas-nulas/README.md).

O valor `|L|=b` é crítico para um raio inicialmente dirigido à garganta: abaixo transmite, acima tem ponto de retorno, no limite pode aproximar órbita crítica. Isso é uma propriedade do modelo normalizado, não detecção de portal real. Usar tolerância, corte distante e classificação de não resolvido; atingir um limite de passos não significa escolher arbitrariamente um céu.

## Energia e estabilidade

Separar três grandezas:

1. **Escala dimensional teórica:** `E*=b c⁴/G`, positiva. Não resolve tensor de energia-momento, energia total assinada ou dinâmica de criação de uma garganta.
2. **Energia fictícia do dispositivo:** integração de potência, perdas e custos com capacidade finita.
3. **Indicador fictício de estabilidade:** função escolhida de energia e tempo; sem status de observável relativístico.

A fórmula de escala é aqui uma análise dimensional declarada: `[b c⁴/G]=kg m²/s²`. Para `b=1 m`, resulta aproximadamente `1,2103×10⁴⁴ J`; não há alegação de que esse seja o custo físico conhecido de um portal. Não atribuir um coeficiente universal a Morris–Thorne/Visser sem derivação específica.

Na configuração legada, `P=5 MW`, `E_max=300 MJ`, `t=2 s` são incompatíveis com carga completa a partir do zero. Proposta: declarar limiar de disparo de 10 MJ ou revisar potência/tempo. Também definir dreno/custos: 10 MJ distribuídos por 60 s correspondem a apenas 166,7 kW antes dos demais custos.

## Sensores e incerteza

Um sensor ToF fornece amostras e estados de qualidade, não a coordenada automática de saída de um portal. O VL53L1X é um exemplo de tecnologia documentada, sem escolha de compra nesta revisão. [Fabricante ST](https://www.st.com/en/imaging-and-photonics-solutions/vl53l1x.html)

Para estimar uma parede, exigir normal e extensão por geometria conhecida, várias amostras ou outra percepção. IMU, distância e câmera têm referenciais/latências distintos. Timestamp, calibração extrínseca e invalidação de dados antigos são requisitos.

O impacto previsto deve receber incerteza de posição/velocidade/vento/parâmetros. A aproximação por Jacobiano é válida localmente; eventos perto de tangência ou resultados multimodais exigem método como amostragem Monte Carlo, com distribuições justificadas. [NIST: propagação de incerteza](https://www.nist.gov/pml/nist-technical-note-1297/nist-tn-1297-appendix-law-propagation-uncertainty)

## Caminho para maior fidelidade

O motor 0.2.0 acrescenta [atmosfera, rajadas e sólidos](ambiente-e-disparo.md). No modo `moist_ideal_gas`, temperatura/pressão/umidade determinam a densidade; no modo `fixed`, a hipótese nominal é preservada. Rajadas são campos prescritos e determinísticos, com tempo absoluto compartilhado. Clima, precipitação e visibilidade também condicionam o disparo, sem inferir forças de chuva, congelamento ou reologia térmica sem calibração.

Primeiro validar o integrador; depois calibrar parâmetros efetivos e medir erro em dados separados. Só então decidir entre múltiplas gotas, deformação ou solver de fluido mais caro. Sem ensaio não há base para escolher o refinamento dominante nem prometer erro em centímetros.

O [fluxo offline de calibração](calibracao.md) já ajusta velocidade/arrasto e volume médio, avaliando disparos separados e identificabilidade local. As observações disponíveis são sintéticas. A coleta e a homologação no aparelho foram deixadas para o final; nenhuma aprovação sintética transforma os parâmetros em medições físicas.

A [renderização de líquido](renderizacao-fluidos.md) usa PBF visual e material dielétrico sem substituir esse modelo efetivo. Coeficientes de coesão/XSPH/absorção são de aparência e não identificam `K`, `n`, tensão superficial ou fragmentação reais. O movimento visual pode divergir do ponto de impacto calibrável; a validação do dispositivo continua pelo núcleo e por observações independentes.
