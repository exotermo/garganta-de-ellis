# 29 — Distância ao primeiro sólido conhecido

**Categoria:** consulta geométrica sobre cena virtual. [MathML](equacoes.mml) · [visualizar](../index.xhtml#29-distancia-solidos).

| Símbolo | Significado e unidade |
|---|---|
| `O`, `D` | Origem em metros e direção unitária do raio |
| `s`, `d` | Parâmetro do raio e distância ao primeiro sólido, m |
| `P`, `n` | Ponto do plano em metros e normal unitária |
| `lo_i`, `hi_i` | Limites de uma caixa alinhada aos eixos, m |
| `t_near`, `t_far` | Entradas/saídas paramétricas da interseção; são distâncias, não segundos |
| `x(t+τ)` | Posição balística integrada em um instante intermediário |

```text
r(s) = O + sD, ||D|| = 1
s_plane = ((P−O)·n)/(D·n)
t_near = max_i min((lo_i−O_i)/D_i, (hi_i−O_i)/D_i)
t_far  = min_i max((lo_i−O_i)/D_i, (hi_i−O_i)/D_i)
interseção válida: t_far ≥ max(0,t_near)
d = menor distância não negativa das interseções sólidas válidas
contato balístico: (x(t+τ)−P)·n = 0
```

Substituir a reta na equação do plano fornece `s_plane`. Para caixas, a interseção dos três intervalos de planos paralelos fornece o intervalo interno. Se uma componente `D_i` é aproximadamente zero, o código testa se a origem está dentro do intervalo daquele eixo e evita a divisão. Referência primária do método: [PBRT 4, Ray–Bounds Intersections](https://www.pbr-book.org/4ed/Shapes/Basic_Shape_Interface).

A parede só conta se `wall_solid=true` e a interseção couber no retângulo finito. O chão e até 32 caixas sólidas também participam. A origem dentro de uma caixa resulta em distância zero; ausência de interseção resulta em `None`/`null`, não em zero. Empates preservam a ordem chão, caixas na ordem configurada e parede.

A trajetória curva é uma consulta separada: refina o cruzamento com cada face usando o RK4 temporal e verifica as outras coordenadas da face. Uma raiz tem tolerância temporal de `1e-10 s`; não se exige que o ponto arredondado coincida exatamente com a coordenada normal da face. Caixas têm extensão mínima de 1 mm, com tolerância de 1 nm na validação. O código não usa apenas a posição no fim do tick, evitando atravessar uma caixa fina sem registrar contato no caso testado.

Há limites: tangências ou múltiplos cruzamentos da mesma face dentro de um passo podem exigir passo menor. Não há malhas arbitrárias, objetos móveis ou raio físico da dose na colisão; trata-se de um projétil pontual. Cruzar o plano do alvo fora do retângulo encerra a tentativa como `OutsideWall`, preservando a regra anterior, sem declarar um impacto sólido.

Exemplo: bico `(0;1,3;0) m`, mira `+Z`, parede em `z=4` e caixa cobrindo a mira desde `z=2` fornecem distância de 2 m à caixa. Sem a caixa, a distância é 4 m à parede. Sem parede sólida e com a mira paralela ao chão, não há alvo. Os testes cobrem também direção paralela, parede finita, origem interna, chão, obstáculo fora do raio mas dentro da trajetória e caixa de 1 mm cruzada por disparo de 1000 m/s.

Código: [scene.rs](../../../crates/portal-core/src/scene.rs) e [testes](../../../crates/portal-core/tests/adverse.rs). A origem do resultado é `known_virtual_geometry`; não há inferência de material ou leitura de sensor.
