# 52 — Abertura ancorada na marca perto das bordas

**Categoria:** regra de projeto (hipótese), introduzida na 0.10.0. [MathML](equacoes.mml) · [visualizar](../index.xhtml#52-ancoragem-borda).

Até a 0.9.1, a abertura ficava sempre centrada no ponto de impacto. Perto de uma borda ou quina da parede, a elipse de 1,40 × 2,80 m não cabia, e o disparo era recusado com `SurfaceTooSmall`, tanto na mira quanto no impacto.

A regra nova trata a marca de fluido como âncora do campo, e não como o centro obrigatório da abertura. Se a abertura não cabe centrada na marca, o centro desliza para dentro da parede, para o ponto mais próximo onde ela cabe. A marca precisa continuar dentro da abertura, a uma distância mínima `m` da borda.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `x`, `y` | marca nas coordenadas da parede (direita, cima), a partir do centro | m |
| `W`, `H` | largura e altura da parede | m |
| `a`, `b` | semieixos da abertura: metade de `portal.width_m` e `portal.height_m` | m |
| `l_x`, `l_y` | quanto o centro pode se afastar do centro da parede | m |
| `c` | centro da abertura | m |
| `m` | `portal.anchor_margin_m`, margem da marca até a borda | m |
| `Δ` | marca menos centro | m |

## Regra

1. **Sem deslizar** (`portal.slide_to_fit=false`, o padrão de `Config`): a abertura é centrada na marca e precisa caber, `|x|+a≤W/2` e `|y|+b≤H/2`. É o comportamento até a 0.9.1.
2. **Deslizando** (`slide_to_fit=true`, nos perfis do aparelho e da rede): o centro é a marca limitada à região possível, `c_x=clamp(x,−l_x,l_x)` com `l_x=W/2−a`, e o mesmo para `y`. É o ponto mais próximo da marca onde a abertura cabe.
3. **A marca dentro da abertura:** `(Δx/(a−m))²+(Δy/(b−m))²≤1`. Fora disso, o disparo continua bloqueado com `SurfaceTooSmall`.
4. **Parede menor que a abertura** (`l_x<0` ou `l_y<0`): sempre bloqueia.

A mesma regra vale na avaliação antes do disparo (`firing::assess`), no impacto (`Simulation`), na boca da rede (`Mouth`), no teste do corpo na abertura e na tela do aparelho, que mostra **PORTAL AJUSTADO**. O evento `impact` traz `opening_center`; o `Snapshot` traz `last_impact.opening_center_m`.

## Hipóteses e limites

- A regra é do projeto, não da física: o campo é fictício. Ela supõe que o campo pode ser formado em qualquer ponto da película e do seu entorno, desde que a marca fique dentro da abertura.
- Só vale para a parede-alvo plana. Dobrar uma abertura sobre duas faces de uma quina exigiria outra regra de travessia e não foi feito.
- `m=0,10 m` é uma escolha de projeto, maior que o raio da película (~2,7 cm, [família 51](../51-pelicula-molhamento/README.md)).

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): parede de 4,0 × 3,6 m com centro em `(0; 1,5; 4)`, abertura de 1,40 × 2,80 m e `m=0,10 m`. Então `l_x=1,3 m` e `l_y=0,4 m`.

- **Marca a 0,3 m da borda direita**, em `x=1,7 m` e `y=−0,25 m` (altura 1,25 m). Centrada, a abertura passaria da borda: `1,7+0,7=2,4>2,0`. O centro desliza para `c=(1,3; −0,25)`, e `Δx=0,4 m`. Como `(0,4/0,6)²=0,44444≤1`, o portal abre.
- **Marca na quina superior**, em `x=1,95 m` e `y=1,75 m`. O centro fica em `(1,3; 0,4)` e `Δ=(0,65; 1,35)`. Como `(0,65/0,6)²+(1,35/1,3)²=2,2520>1`, o disparo continua bloqueado.

## Código e testes

Código: `Wall::opening_center` em [ballistics.rs](../../../crates/portal-core/src/physics/ballistics.rs); uso em [firing.rs](../../../crates/portal-core/src/firing.rs), [simulation.rs](../../../crates/portal-core/src/simulation.rs) e [handheld.rs](../../../crates/portal-core/src/handheld.rs).

Testes em [anchor.rs](../../../crates/portal-core/tests/anchor.rs):

- os dois exemplos acima;
- uma margem maior bloqueia a marca da borda;
- uma parede menor que a abertura bloqueia;
- com a regra desligada, volta o comportamento antigo;
- disparo de ponta a ponta perto da borda: o portal abre com o centro em `x=1,3 m`.
