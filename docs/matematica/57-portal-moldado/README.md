# 57 — Portal moldado ao terreno

**Categoria:** regra de projeto (hipótese), introduzida na 0.12.0. [MathML](equacoes.mml) · [visualizar](../index.xhtml#57-portal-moldado).

Até a 0.11.0, a abertura era uma elipse plana de `W × H` que precisava caber inteira numa face. A caixa de teste, menor que 1,40 × 2,80 m, recusava o tiro com `surface_too_small`. Perto de outra caixa, a elipse no chão era desenhada por cima do sólido.

Com `portal.drape = true` (perfis do aparelho e `mobile`), a marca do líquido vira o portal **onde o jato molhou**. A marca é a seção elíptica do jato projetada ao longo do tiro sobre a cena. Por isso ela:

- dobra da face da caixa para o chão;
- contorna quinas e fica escondida atrás de sólidos;
- se alonga com o ângulo de incidência.

Só a face externa da parede recusa a marca. O `Config` padrão e o perfil `traversal` continuam com a abertura plana das famílias [52](../52-ancoragem-borda/README.md) e [55](../55-portal-superficies/README.md).

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `P` | ponto de impacto do jato (centro da marca) | m |
| `d` | direção do jato no impacto (unitária) | — |
| `n` | normal da face atingida, para fora | — |
| `Π` | plano perpendicular a `d` por `P` (seção do jato) | — |
| `u`, `r` | eixos de `Π`: `u` é a vertical do mundo projetada em `Π`, `r = u × (−d)` | — |
| `V` | volume da dose (`fluid.shot_ml`) | m³ |
| `h_p` | espessura da película da marca (`portal.film_thickness_m`) | m |
| `A` | área da marca numa face plana | m² |
| `κ` | proporção `H/W` do portal | — |
| `θ` | ângulo de incidência, `cos θ = max(|d·n|, cos_min)` | — |
| `a`, `b` | semieixos da seção em `Π` | m |
| `D` | alcance da marca ao longo do tiro (`portal.drape_depth_m`) | m |
| `s` | abertura, de 0 a 1 | — |

## Regra

1. **Área pela dose.**
   - `A = V/h_p`.
   - Com `h_p = 0`, vale `A = π W H/4`, a elipse do perfil.
   - Nos perfis, `h_p` foi calibrado para manter os 1,40 × 2,80 m em incidência normal.
2. **Seção do jato.**
   - `π a b = A cos θ` e `b = κ a`.
   - Projetada numa face plana, a seção volta a ter área `A` e se alonga `1/cos θ` na direção do tiro.
   - `cos_min = portal.min_incidence_cos` (padrão 0,2) limita o alongamento dos tiros rasantes.
3. **Pertencer à marca.** Um ponto `X` de uma face com normal `n` está molhado quando valem as quatro condições:
   - `(X−P)·r` e `(X−P)·u` caem na elipse de semieixos `a√s` e `b√s`;
   - a face olha para o jato: `n·d < 0`;
   - `|(X−P)·d| ≤ D`, com o padrão `D = b (1 + tan θ)`: cabe a marca inteira numa face plana, mais `b` para a dobra;
   - nada bloqueia o raio de `X` em direção a `−d` até a frente da marca. Isso inclui a caixa, o chão e a parede.
4. **Travessia por qualquer parte.**
   - **Onde o corpo pode entrar.** Onde a marca está aberta e estável, uma face deixa de ser sólida para o corpo se toda a pegada dele nela estiver molhada:
     - numa face horizontal, a pegada é um disco de raio `r_corpo`;
     - numa face vertical, é o retângulo da cápsula projetada.
   - **Entrada.** O corpo cruza quando o centro passa pelo plano da face num ponto molhado `X`.
   - **Posição na saída.** As coordenadas de `X` em `Π`, escaladas por `(W/2)/a` e `(H/2)/b`, dão o ponto na boca de saída.
   - **Encaixe na saída.** Se o corpo não couber ali, ele desliza em linha reta para o centro da saída até caber (mesma ideia do `slide_to_fit`).
   - **Velocidade.** Ela gira pelo referencial local da face (normal `n`, `u` projetado nela). Quem cai numa marca no chão sai pela normal da saída, com o mesmo módulo.
   - **Corpo em pé.** Ele continua em pé. Entrando por uma face horizontal, os pés ficam no chão na saída.
   - **Corpo maior que a marca.** Se a marca molha a face mas não a pegada inteira, a passagem é recusada com `body_does_not_fit`.
5. **Volta.**
   - **Onde a linha do jato toca.** O corpo cruza a saída num ponto que se converte em coordenadas de `Π`. A linha do jato por esse ponto acha a face molhada de onde o corpo sai.
   - **Saindo de uma face horizontal.** É uma subida, então exige `v_n² ≥ 2 g h`, senão `too_slow_to_rise`.
   - **Saindo de uma face vertical.** Os pés vão para o chão.

## Hipóteses e limites

- A regra é do projeto, não da física: o campo é fictício. O líquido real não para numa elipse exata nem pula o trecho escondido atrás de uma quina.
- **A área não depende do ângulo.** A espessura `h_p` é uniforme e o volume se conserva, então inclinar o tiro não aumenta nem diminui a área, só a forma muda.
- **A seção é a mesma para o jato inteiro.** A gravidade entre a caixa e o chão não é levada em conta, e por isso a parte do jato que passa pela caixa cai no chão sem a curva da queda.
- **As amostras da pegada são conservadoras.** São 9 pontos, então algumas poses na borda são recusadas mesmo cabendo.
- **Uma marca na face de uma caixa** deixa o corpo entrar pela face: a caixa deixa de ser sólida onde a pegada está molhada.
- Faces inclinadas não existem na cena atual (só chão, parede e caixas alinhadas aos eixos).

## Exemplo

Perfil [co2.toml](../../../config/handheld/co2.toml): `W = 1,4 m`, `H = 2,8 m`, `κ = 2`, `V = 30 ml`.

- **Área.**
  - `A = π · 1,4 · 2,8/4 = 3,07876 m²`.
  - Para manter essa área, `h_p = 30 ml/A = 9,7442 µm` (o perfil usa `9,744 µm`).
- **Caixa `local_crate`.**
  - Tiro de `(0; 1,3; 0)` na face frontal, `cos θ = 0,74191`.
  - `a = √(A cos θ/(2π)) = 0,60294 m`, `b = 1,20588 m` e `D = b (1 + tan θ) = 2,29569 m`.
  - A face tem 0,6 × 0,8 m, menor que a marca. A marca molha a face, passa por cima da caixa e dobra para o chão à frente dela. O chão logo atrás da caixa fica escondido.
- **Tiro rasante no chão.**
  - Alvo a 3,2 m, `cos θ = 1,3/√(1,3² + 3,2²) = 0,37638`.
  - `a = 0,42945 m`, `b = 0,85889 m`.
  - No chão, a marca tem `2a = 0,859 m` de largura e `2b/cos θ = 4,564 m` de comprimento. A área continua `π a b/cos θ = A`.

## Código e testes

Código:

- `Drape` (seção, `covers`, `surface_point`, `local_mouth`) em [drape.rs](../../../crates/portal-core/src/drape.rs);
- a marca no impacto, em [simulation.rs](../../../crates/portal-core/src/simulation.rs) e [opening.rs](../../../crates/portal-core/src/opening.rs);
- a travessia (`face_open`, `drape_entry`, `drape_return`) em [player.rs](../../../crates/portal-core/src/player.rs);
- a absorção da película onde a marca molha, em [liquid.rs](../../../crates/portal-render/src/liquid.rs).

Testes:

- [drape.rs](../../../crates/portal-core/tests/drape.rs): a caixa pequena aceita e a marca dobra para o chão; tiro rasante com área preservada; ida pela caixa e volta para o terreno; corpo grande demais; queda pela marca no chão; e o modo plano recusando a caixa, como antes;
- testes unitários em `drape.rs`: elipse do perfil em incidência normal e área preservada em incidência oblíqua.
