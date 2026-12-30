# Fenda e distorção do espaço-tempo — 0.5.0

O efeito agora curva a imagem **ao redor** do portal e abre uma ruptura estreita antes de alargá-la. A parede deixa de parecer apenas uma superfície com uma textura sobreposta: suas linhas se deformam na vizinhança da abertura. A fenda ganha borda irregular, profundidade aparente e pequenas franjas de cor.

```bash
bash scripts/run.sh desktop --config config/visual/rift.toml --backend vulkan
```

Espaço inicia a carga e o disparo. Use − para câmera lenta, P para pausar e S para capturar. O perfil começa sem energia; o efeito externo aparece após o impacto, acompanhando `Snapshot.aperture`. O mesmo campo encolhe quando o portal colapsa. CPU renderer/CLI continuam sendo a referência anterior; o campo novo é aplicado no caminho GPU.

Desde 0.6.0, o [modo de rede](navegacao-e-portais.md) relaciona a energia específica assumida do campo ao ganho desta distorção e acrescenta bocas conectadas. Não altera sua classificação como modelo artístico.

## A equação implementada

O código usa coordenadas `q` normalizadas pelos semieixos da abertura. Para `r²=q·q`, raio de suporte `R`, núcleo positivo `ε`, abertura `A` e intensidade `κ`:

```text
w = max(1 − r²/R², 0)
k = κ sqrt(A)
ψ(q) = (k/2) ln(1 + r²/ε²) w³
∇ψ = k q [w³/(r²+ε²) − 3w² ln(1+r²/ε²)/R²]
q_amostrado = q − ∇ψ + movimento_artístico
```

Esse potencial regularizado define um deslocamento visual finito no centro e nulo fora do suporte. O gradiente é analítico; não há diferenças finitas por pixel. O termo `movimento_artístico` acrescenta torção e ondulações dependentes do tempo simulado. O deslocamento total fica limitado a 0,45 unidade normalizada para conter deformações excessivas. No raio de suporte, potencial e gradiente tendem a zero. Intensidades altas podem produzir dobras intencionais; o mapeamento não é necessariamente injetivo.

O shader cruza o plano da fenda, desloca o ponto de amostragem e consulta novamente a geometria com o raio curvado. Reutiliza a interseção inicial quando o campo não atua e faz no máximo uma consulta adicional de sólidos por amostra afetada. Isso distorce parede/fundo; não aplica uma deformação indiscriminada à imagem final.

Se um sólido está antes do plano, o raio permanece original. Um raio desviado que encontraria outro sólido antes da fenda também é recusado. Partículas mantêm sua profundidade e trajetória; o fundo visto através da refração do líquido pode receber o campo. O texto é composto depois, preservando sua legibilidade. Bloom continua sendo um brilho de composição e pode cruzar bordas como antes.

No par conectado, a visão interna preserva a perspectiva da transformação usada pela travessia. A correção de 2026-10-18 mantém o raio original quando ele, ou seu candidato deformado, toca a abertura com margem normalizada de 1,1, incluindo a ondulação da borda. Assim, o campo externo não dobra nem inverte trechos da imagem do destino. O efeito continua no exterior, e o modo óptico sem par mantém seu comportamento. A regra e o exemplo estão na família [39](matematica/39-campo-distorcao/README.md).

## Lente de Ellis e boca líquida (0.12.0)

Desde a 0.12.0, o padrão é `lens = "ellis"`. A luz em volta de cada boca aberta é desviada pela deflexão das geodésicas nulas de Ellis, `α = 2K(1/ρ) − π`, e não mais pela tela de fase artística descrita abaixo. A boca é desenhada como uma película fina do gel, com:

- reflexão de Fresnel e interferência de Airy em RGB;
- absorção na espessura da película;
- ondas do impacto;
- menisco na borda;
- um brilho fraco do campo no lugar do anel neon.

Toda boca aberta é desenhada, até 8. A marca moldada aparece em qualquer face molhada.

- **`throat_ratio`** (padrão 2, faixa 1,05–8) é quantas vezes o semieixo da boca excede o raio da garganta. Valores perto de 1 dobram a imagem em várias cópias.
- **`lens = "artistic"`** volta à tela de fase e usa `strength`, `core_radius`, `falloff_radius`, `twist` e `ripple`.

A regra e o exemplo estão na família [58](matematica/58-optica-liquida/README.md).

## Como a fenda se abre

O fator horizontal começa em `slit_width_ratio` e tende a 1 com `smoothstep(0,04;0,85;A)`. Assim, a abertura começa como um corte fino, com pequenas irregularidades no eixo, antes de alcançar a elipse final. O tamanho geral continua seguindo `sqrt(A)`.

O interior consulta o atlas óptico existente com uma compressão radial controlada por `depth`, sombreamento central e separação discreta dos canais vermelho/azul perto da borda. Essa profundidade é uma composição visual: não altera o raio físico da garganta nem integra uma métrica temporal. A área da máscara irregular durante a abertura não equivale à área ideal `πabA` do núcleo; o cabimento continua calculado pelo modelo físico existente.

## Parâmetros

`[render.rift]` é opcional no schema 1. Valores omitidos usam os padrões abaixo; todos os números precisam ser finitos.

| Campo | Padrão | Faixa | Efeito |
|---|---:|---:|---|
| `enabled` | true | booleano | Desativa todo o efeito novo quando false |
| `lens` | `"ellis"` | `"ellis"` ou `"artistic"` | Deflexão de Ellis (família 58) ou tela de fase (abaixo) |
| `throat_ratio` | 2,0 | 1,05–8 | Semieixo da boca ÷ raio da garganta, só para `ellis` |
| `strength` | 0,18 | 0–0,4 | Amplitude do potencial |
| `core_radius` | 0,28 | 0,1–1 | Regularização central |
| `falloff_radius` | 2,4 | 1,2–4 | Extensão do campo em coordenadas da abertura |
| `twist` | 0,055 | 0–0,2 | Movimento tangencial |
| `ripple` | 0,035 | 0–0,15 | Ondulações radiais |
| `slit_width_ratio` | 0,08 | 0,02–1 | Largura relativa inicial do corte |
| `depth` | 0,45 | 0–1,5 | Profundidade aparente do interior |

`strength=0` desativa apenas o potencial: torção, ondulações e formato ainda podem atuar. Para desligar tudo, use `enabled=false`; para isolar o potencial, use `twist=0` e `ripple=0`. O perfil [rift.toml](../config/visual/rift.toml) aumenta a intensidade para inspeção.

Os controles da tela de fase são adimensionais e artísticos. O tempo usa segundos simulados módulo 4096, como nos efeitos anteriores; pode haver mudança de fase nessa fronteira. Não há aleatoriedade por quadro. O campo é congelado ao pausar.

## Relação com a física

A relatividade geral relaciona geometria e matéria pela equação de Einstein, `Gμν + Λgμν = (8πG/c⁴)Tμν`. Essa relação não fornece uma receita comprovada para abrir uma fenda com um dispositivo. Ela não está sendo resolvida pelo novo efeito. A distinção entre tensor geométrico e matéria/energia é apresentada no [material do LIGO](https://dcc.ligo.org/public/0033/G000162/000/G000162-00.pdf).

O projeto já integra geodésicas em uma **métrica estática de Ellis**, documentada nas famílias [14](matematica/14-metrica-ellis/README.md) e [15](matematica/15-geodesicas-nulas/README.md). Esse modelo fornece direções ópticas ao atlas. A construção de imagens por métricas/geodésicas aparece em [James et al.](https://arxiv.org/html/1502.03809v1); a deflexão específica de Ellis é analisada por [Nakajima e Asada](https://arxiv.org/abs/1204.3710). Nenhuma dessas referências deduz o potencial compacto ou a fenda irregular usados aqui: ambos são escolhas próprias de arte.

O campo ψ não é potencial gravitacional em SI, não é uma solução dinâmica de Einstein e não representa uma nova topologia computada. Não altera gravidade, balística, dose, energia, colisões ou destino. O custo energético do aparelho continua sendo a regra fictícia separada do núcleo.

## Implementação e verificação

- [rift_settings.rs](../crates/portal-core/src/rift_settings.rs): configuração e validação.
- [rift.rs](../crates/portal-render/src/rift.rs): referência `f64` do potencial, gradiente e deslocamento.
- [rift.wgsl](../crates/portal-desktop/src/rift.wgsl): campo, abertura estreita e consulta do raio com oclusão.
- [composite.wgsl](../crates/portal-desktop/src/composite.wgsl): integração ao fundo e à refração, profundidade e franjas.
- [testes numéricos](../crates/portal-render/tests/rift.rs), [configuração](../crates/portal-core/tests/rift.rs) e [teste gráfico](../crates/portal-desktop/src/gpu.rs).

São mais 32 bytes de uniformes por quadro: agora 1328 bytes no total, sem novas texturas, passes, dependências ou compute shaders. A referência `f64` verifica o gradiente por diferenças finitas independentes, centro, suporte, continuidade da largura, repetição e limite do deslocamento. Os testes GPU verificam deformação fora da máscara, preservação do primeiro plano, identidade quando fechado e congelamento em pausa. Igualdade entre drivers não é garantida.

Equações estruturadas: [39 — potencial](matematica/39-campo-distorcao/README.md) e [40 — ruptura](matematica/40-abertura-fenda/README.md). Veja os [resultados, imagens e logs](resultado-fenda.md). Medição e homologação no aparelho continuam para a última etapa.
